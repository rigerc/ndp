'use strict';

const albums = [
  { title: 'Night Ferry', artist: 'The Low Tides', year: 2024, genre: 'Indie', format: 'FLAC', depth: 24, cover: 0 },
  { title: 'Paper Planets', artist: 'Ines Morrow', year: 2023, genre: 'Electronic', format: 'FLAC', depth: 16, cover: 1 },
  { title: 'Slow Weather', artist: 'Kestrel', year: 2025, genre: 'Folk', format: 'ALAC', depth: 16, cover: 2 },
  { title: 'Copper Line', artist: 'Ada Venn Trio', year: 1974, genre: 'Jazz', format: 'FLAC', depth: 24, cover: 3 },
  { title: 'Small Hours', artist: 'Oren Field', year: 2022, genre: 'Electronic', format: 'Opus', depth: 16, cover: 4 },
  { title: 'Glass Coast', artist: 'Mira Hale', year: 2025, genre: 'Indie', format: 'FLAC', depth: 24, cover: 5 },
  { title: 'Low Ceiling', artist: 'Marcus Hale Quartet', year: 1971, genre: 'Jazz', format: 'FLAC', depth: 24, cover: 4 },
  { title: 'Rainy Stanza', artist: 'Ruth Okafor', year: 1978, genre: 'Jazz', format: 'FLAC', depth: 24, cover: 2 },
  { title: 'Tin Roof Waltz', artist: 'The Delmar Six', year: 1976, genre: 'Jazz', format: 'FLAC', depth: 24, cover: 1 },
  { title: 'North Platform', artist: 'Ada Venn Trio', year: 1977, genre: 'Jazz', format: 'FLAC', depth: 24, cover: 5 },
  { title: 'Brass Weather', artist: 'Leon Abara', year: 1973, genre: 'Jazz', format: 'FLAC', depth: 24, cover: 3 },
  { title: 'Late Shift', artist: 'Marcus Hale Quartet', year: 1979, genre: 'Jazz', format: 'ALAC', depth: 16, cover: 0 },
  { title: 'Open Window', artist: 'Ruth Okafor', year: 1975, genre: 'Jazz', format: 'FLAC', depth: 24, cover: 5 },
];

const track = (title, album, duration, plays = 0, rating = 0, rate = 96) => ({
  ...albums[album], album: albums[album].title, title, duration, plays, rating, rate,
});

const ferry = [
  track('Harbour Lights', 0, 257, 8, 4),
  track('Signal Fires', 0, 232),
  track('Deckhand', 0, 245),
  track('Salt in the Radio', 0, 211),
  track('Crossing at Dawn', 0, 312),
  track('Ropes and Rain', 0, 224),
  track('Night Ferry', 0, 380),
];

const songs = [
  track('Low Ceiling', 6, 468, 0, 0, 192),
  track('Quiet Exit', 6, 305, 2, 3, 192),
  track('Brass Weather', 10, 500, 1, 4),
  track('Blue Lantern', 3, 341),
  track('Second Avenue Walk', 3, 363, 3, 4),
  track('Open Window', 12, 298, 6, 4, 88.2),
  track('Tin Roof Waltz', 8, 237),
  track('North Platform', 9, 554, 2, 5, 192),
  track('Rainy Stanza', 7, 322, 0, 3),
  ...ferry,
  ...[1, 2, 4, 5, 11].map((album) => track(albums[album].title, album, 244)),
];

const playlists = [
  { title: 'Unplayed 70s jazz', description: 'Jazz · 1970–1979 · never played', icon: 'rules' },
  { title: 'Recently added', description: 'Added in the last 30 days', icon: 'clock' },
  { title: 'Forgotten favourites', description: 'Loved · last played over a year ago', icon: 'heart' },
];

const lyrics = [
  'The last boat leaves at ten past nine',
  'You count the lamps along the line',
  'And every light says stay a while',
  'The water keeps a borrowed smile',
  'We fold the map, we let it go',
  'The harbour hums a tune we know',
];

const paths = {
  album: '<rect x="3" y="3" width="18" height="18" rx="3"/><circle cx="12" cy="12" r="4"/><circle cx="12" cy="12" r=".7"/>',
  arrow: '<path d="M4 12h15m-6-6 6 6-6 6"/>',
  back: '<path d="M20 12H5m6-6-6 6 6 6"/>',
  camera: '<path d="M4 7h4l2-3h4l2 3h4a1 1 0 0 1 1 1v11H3V8a1 1 0 0 1 1-1z"/><circle cx="12" cy="13" r="3"/>',
  check: '<path d="m5 12 4 4L19 6"/>',
  chevron: '<path d="m9 6 6 6-6 6"/>',
  close: '<path d="m6 6 12 12M18 6 6 18"/>',
  clock: '<circle cx="12" cy="12" r="8"/><path d="M12 7v5l3 2"/>',
  columns: '<rect x="3" y="5" width="18" height="14" rx="2"/><path d="M9 5v14m6-14v14"/>',
  desktop: '<rect x="3" y="4" width="18" height="13" rx="2"/><path d="M12 17v4m-4 0h8"/>',
  down: '<path d="m6 9 6 6 6-6"/>',
  filter: '<path d="M4 7h16M7 12h10m-7 5h4"/><circle cx="8" cy="7" r="1.5" fill="currentColor"/>',
  heart: '<path d="M20.8 8.6c0 4.4-8.8 9.9-8.8 9.9S3.2 13 3.2 8.6a4.5 4.5 0 0 1 8.8-1 4.5 4.5 0 0 1 8.8 1z"/>',
  home: '<path d="m3 10 9-7 9 7v10h-6v-6H9v6H3z"/>',
  library: '<path d="M4 5h3v14H4zm7 0h3v14h-3zm6 1 3-.8 4 13-3 .8z" transform="translate(-1 0)"/>',
  lyrics: '<path d="M4 5h16M4 10h13M4 15h16M4 20h8"/>',
  music: '<path d="M10 17V5l10-2v12M10 9l10-2"/><ellipse cx="7" cy="17" rx="3" ry="2"/><ellipse cx="17" cy="15" rx="3" ry="2"/>',
  next: '<path d="M6 5v14l11-7z" fill="currentColor"/><path d="M19 5v14"/>',
  pause: '<path d="M8 5v14m8-14v14" stroke-width="3"/>',
  phone: '<rect x="7" y="3" width="10" height="18" rx="2"/><path d="M11 18h2"/>',
  play: '<path d="m8 5 11 7-11 7z" fill="currentColor"/>',
  plus: '<path d="M12 5v14M5 12h14"/>',
  prev: '<path d="m18 5-11 7 11 7z" fill="currentColor"/><path d="M5 5v14"/>',
  queue: '<path d="M3 6h13M3 12h13M3 18h8m4-2 5 3-5 3z"/>',
  record: '<circle cx="12" cy="12" r="9"/><circle cx="12" cy="12" r="2"/><path d="M6 12a6 6 0 0 1 6-6m6 6a6 6 0 0 1-6 6"/>',
  repeat: '<path d="m16 3 4 4-4 4M4 11V9a2 2 0 0 1 2-2h14M8 21l-4-4 4-4m12 0v2a2 2 0 0 1-2 2H4"/>',
  rules: '<path d="M4 5h16M4 12h16M4 19h16"/><circle cx="8" cy="5" r="2" fill="var(--surface)"/><circle cx="16" cy="12" r="2" fill="var(--surface)"/><circle cx="11" cy="19" r="2" fill="var(--surface)"/>',
  search: '<circle cx="10.5" cy="10.5" r="6"/><path d="m15 15 5 5"/>',
  shuffle: '<path d="M3 6h3c4 0 7 12 11 12h4m-4-4 4 4-4 4M3 18h3c4 0 7-12 11-12h4m-4-4 4 4-4 4"/>',
  volume: '<path d="M4 9h4l4-4v14l-4-4H4zM16 8a6 6 0 0 1 0 8m2-11a10 10 0 0 1 0 14"/>',
  wave: '<path d="M3 10v4m3-7v10m3-14v18m3-15v12m3-9v6m3-10v14m3-9v4"/>',
};
