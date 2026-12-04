//! cpal output backend.

use std::str::FromStr;
use std::sync::atomic::Ordering;
use std::time::Duration;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{DeviceId, FromSample, SampleFormat, SizedSample, StreamConfig};
use rtrb::RingBuffer;

use crate::output::{OpenedOutput, Renderer, Shared, ring_capacity};
use crate::types::{AudioError, OutputDevice, OutputSelection, Result};

fn out_err(e: impl std::fmt::Display) -> AudioError {
    AudioError::Output(e.to_string())
}

pub(crate) fn list() -> Vec<OutputDevice> {
    let host = cpal::default_host();
    let default_id = host
        .default_output_device()
        .and_then(|d| d.id().ok())
        .map(|i| i.to_string());
    let Ok(devices) = host.output_devices() else {
        return Vec::new();
    };
    devices
        .filter_map(|d| {
            let id = d.id().ok()?.to_string();
            let name = d
                .description()
                .map(|x| x.name().to_owned())
                .unwrap_or_else(|_| id.clone());
            Some(OutputDevice {
                is_default: default_id.as_deref() == Some(id.as_str()),
                id,
                name,
            })
        })
        .collect()
}

pub(crate) fn open(sel: &OutputSelection, buffer: Duration, volume: f32) -> Result<OpenedOutput> {
    let host = cpal::default_host();
    let device = match sel {
        OutputSelection::Device(id) => {
            let id = DeviceId::from_str(id).map_err(out_err)?;
            host.device_by_id(&id)
                .ok_or_else(|| AudioError::Output(format!("device {id} not found")))?
        }
        _ => host
            .default_output_device()
            .ok_or_else(|| AudioError::Output("no default output device".into()))?,
    };
    let name = device
        .description()
        .map(|d| d.name().to_owned())
        .unwrap_or_default();
    let supported = device.default_output_config().map_err(out_err)?;
    let format = supported.sample_format();
    let config: StreamConfig = supported.into();
    let rate = config.sample_rate;
    let channels = config.channels;
    let (producer, cons) = RingBuffer::<f32>::new(ring_capacity(buffer, rate, channels));
    let shared = Shared::new(volume);
    let renderer = Renderer::new(cons, shared.clone(), channels, rate);
    let stream = match format {
        SampleFormat::F32 => build::<f32>(&device, config, renderer, &shared)?,
        SampleFormat::I16 => build::<i16>(&device, config, renderer, &shared)?,
        SampleFormat::I32 => build::<i32>(&device, config, renderer, &shared)?,
        SampleFormat::U16 => build::<u16>(&device, config, renderer, &shared)?,
        other => {
            return Err(AudioError::Output(format!(
                "unsupported sample format {other}"
            )));
        }
    };
    stream.play().map_err(out_err)?;
    Ok(OpenedOutput {
        name,
        sample_rate: rate,
        channels,
        producer,
        shared,
        _guard: Box::new(stream),
    })
}

/// Largest callback buffer rendered in one go for non-f32 devices; bigger callbacks loop.
const SCRATCH_SAMPLES: usize = 16_384;

fn build<T>(
    device: &cpal::Device,
    config: StreamConfig,
    mut renderer: Renderer,
    shared: &std::sync::Arc<Shared>,
) -> Result<cpal::Stream>
where
    T: SizedSample + FromSample<f32>,
{
    let channels = usize::from(config.channels).max(1);
    let scratch_len = SCRATCH_SAMPLES - SCRATCH_SAMPLES % channels;
    // Allocated here, outside the callback.
    let mut scratch = vec![0.0f32; scratch_len];
    let lost = shared.clone();
    device
        .build_output_stream::<T, _, _>(
            config,
            move |data: &mut [T], _| {
                for part in data.chunks_mut(scratch_len) {
                    let buf = &mut scratch[..part.len()];
                    renderer.fill(buf);
                    for (o, s) in part.iter_mut().zip(buf.iter()) {
                        *o = T::from_sample(*s);
                    }
                }
            },
            move |err| {
                if err.kind() != cpal::ErrorKind::DeviceChanged {
                    lost.device_lost.store(true, Ordering::Release);
                }
            },
            None,
        )
        .map_err(out_err)
}
