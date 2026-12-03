'use strict';

const desktopScreens = {
  home: 'Home', albums: 'Albums', songs: 'Songs', 'now-playing': 'Now Playing',
  search: 'Search', 'smart-playlist': 'Smart playlist', settings: 'Phone remote',
};
const phoneScreens = {
  'phone-playing': 'Now playing', 'phone-library': 'Library', 'phone-pair': 'Add a desktop',
};
const screens = { ...desktopScreens, ...phoneScreens };
const songColumns = ['Artist', 'Album', 'Year', 'Genre', 'Format', 'Time', 'Plays', 'Rating', 'Sample rate'];
const ruleOptions = {
  Genre: ['is', 'is not'], Year: ['is in the range', 'is'],
  'Play count': ['is less than', 'is greater than', 'is'],
  Rating: ['is greater than', 'is less than', 'is'], 'Album loved': ['is'],
};
const defaultRules = [
  { field: 'Genre', op: 'is', value: 'Jazz' },
  { field: 'Year', op: 'is in the range', value: '1970–1979' },
  { field: 'Play count', op: 'is less than', value: '1' },
];
const state = {
  view: 'home', current: ferry[0], queue: ferry.slice(1), history: [],
  progress: 108, playing: true, loved: new Set(), volume: 68, shuffle: false, repeat: false,
  rating: ferry[0].rating, query: '', searchType: 'All', searchIndex: 0,
  genre: '', decade: '', format: '', hiRes: false, songGenre: '', songDepth: false,
  albumSort: 'Recently added', songSort: 'Title', songDescending: false,
  columns: new Set(songColumns.filter((column) => column !== 'Sample rate')),
  phoneTab: 'Playlists', phoneQuery: '', phonePanel: '', pairing: false, remoteEnabled: true,
  devices: ["Sam’s phone", 'Kitchen tablet'], desktop: 'studio-desktop', pairingTarget: 'living-room-pc',
  playlistName: 'Unplayed 70s jazz', rules: structuredClone(defaultRules), anyRules: [],
  order: 'Random', limit: 100, visibility: 'Private',
};
const app = document.querySelector('#app');

const safe = (value) => String(value ?? '').replace(/[&<>"']/g, (char) => ({
  '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;',
})[char]);
const icon = (name, size = 20) =>
  `<svg width="${size}" height="${size}" viewBox="0 0 24 24" fill="none" stroke="currentColor"
    stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${paths[name]}</svg>`;
const time = (seconds) => `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, '0')}`;
const coverPosition = (index) => `${index % 3 * 50}% ${index > 2 ? 100 : 0}%`;
const art = (item, extra = '') =>
  `<span class="art ${extra}" style="--cover-position:${coverPosition(item.cover)}" aria-hidden="true"></span>`;
const pageLink = (route, label, glyph, className = '') =>
  `<a href="#${route}" class="${className}"${state.view === route ? ' aria-current="page"' : ''}>
    ${glyph ? icon(glyph) : ''}<span>${label}</span></a>`;
const iconButton = (glyph, label, action, attrs = '') =>
  `<button type="button" class="icon-button" data-action="${action}" aria-label="${label}" title="${label}" ${attrs}>${icon(glyph)}</button>`;
const actionButton = (label, action, glyph = '', variant = '', props = '') =>
  `<button type="button" class="button ${variant}" data-action="${action}" ${props}>${glyph ? icon(glyph, 18) : ''}${label}</button>`;
const options = (values, current) => values.map((value) =>
  `<option value="${safe(value)}"${value === current ? ' selected' : ''}>${safe(value)}</option>`).join('');
const playLabel = () => state.playing ? 'Pause' : 'Play';
const playIcon = () => state.playing ? 'pause' : 'play';
const currentIndex = () => songs.indexOf(state.current);
const desktopView = () => !Object.hasOwn(phoneScreens, state.view);
const sortText = (a, b) => a.localeCompare(b, 'en');
const matches = (value, query) => value.toLocaleLowerCase().includes(query.trim().toLocaleLowerCase());
const say = (text) => { document.querySelector('#announcement').textContent = text; };

function sidebar() {
  const links = [['home', 'Home', 'home'], ['albums', 'Albums', 'album'], ['songs', 'Songs', 'music'],
    ['now-playing', 'Now Playing', 'wave']];
  return `<aside class="sidebar">
    <a class="wordmark" href="#home">${icon('record', 32)}<span>Navidrome<small>Desktop player</small></span></a>
    <nav aria-label="Library" class="side-group">
      <span class="label">Library</span>
      ${links.map(([route, label, glyph]) => pageLink(route, label, glyph, 'side-link')).join('')}
    </nav>
    <nav aria-label="Smart playlists" class="side-group">
      <div class="side-heading"><span class="label">Smart playlists</span>
        ${iconButton('plus', 'New smart playlist', 'new-playlist')}</div>
      ${playlists.map((playlist, index) => `<button class="side-link playlist-link" data-action="load-playlist" data-index="${index}"${state.view === 'smart-playlist' && state.playlistName === playlist.title ? ' aria-current="page"' : ''}>
        ${icon(playlist.icon, 17)}<span>${playlist.title}</span></button>`).join('')}
    </nav>
    <div class="side-bottom">
      ${pageLink('settings', 'Phone remote', 'phone', 'side-link')}
      <div class="sync"><i class="dot"></i><span>Navidrome synced</span></div>
    </div>
  </aside>`;
}

function desktopHeader(view) {
  return `<header class="topbar">
    <div class="compact-brand">${pageLink('home', 'Navidrome', 'record')}</div>
    <div class="breadcrumb"><span>All libraries</span>${icon('chevron', 14)}<span>${desktopScreens[view]}</span></div>
    <div class="top-actions">
      <a class="search-trigger" href="#search">${icon('search', 18)}<span>Search library</span><kbd>Ctrl K</kbd></a>
      ${pageLink('phone-playing', 'Android preview', 'phone', 'button device-link')}
    </div>
  </header>`;
}

function wave(size = 64) {
  const fill = Math.round(state.progress / state.current.duration * size);
  return `<div class="wave" data-wave-size="${size}">
    <div class="wave-bars" aria-hidden="true">${Array.from({ length: size }, (_, i) => {
      const height = 14 + 63 * Math.abs(Math.sin(i * 0.39) * Math.cos(i * 0.12)) + 18 * Math.abs(Math.sin(i * 1.77));
      return `<i style="--bar-height:${height.toFixed(1)}%"${i < fill ? ' class="heard"' : ''}></i>`;
    }).join('')}</div>
    <input type="range" min="0" max="${state.current.duration}" value="${state.progress}" aria-label="Playback position" data-input="seek">
  </div>`;
}

function transport(extra = '') {
  return `<div class="transport ${extra}">
    ${iconButton('shuffle', 'Shuffle', 'shuffle', `aria-pressed="${state.shuffle}"`)}
    ${iconButton('prev', 'Previous track', 'previous')}
    <button class="play-button" type="button" data-action="toggle-play" aria-label="${playLabel()}" title="${playLabel()}">${icon(playIcon(), 21)}</button>
    ${iconButton('next', 'Next track', 'next')}
    ${iconButton('repeat', 'Repeat', 'repeat', `aria-pressed="${state.repeat}"`)}
  </div>`;
}

function volume() {
  return `<label class="volume">${icon('volume', 18)}
    <input type="range" min="0" max="100" value="${state.volume}" data-input="volume" aria-label="Desktop volume" style="--value:${state.volume}%">
    <span class="volume-value">${state.volume}%</span></label>`;
}

function trackMeta(item, secondary = item.artist) {
  return `<span class="track-meta"><strong>${safe(item.title)}</strong><small>${safe(secondary)}</small></span>`;
}

function player() {
  const current = state.current;
  return `<footer class="player" aria-label="Desktop playback">
    <a href="#now-playing" class="player-track">${art(current)}${trackMeta(current, `${current.artist} · ${current.album}`)}</a>
    ${transport()}
    <div class="player-progress"><span class="elapsed">${time(state.progress)}</span>${wave()}<span>${time(current.duration)}</span></div>
    <div class="player-output">${volume()}<span class="output-name">${icon('desktop', 14)} Desk DAC</span></div>
  </footer>`;
}

function queue() {
  return `<aside class="queue" aria-label="Playback queue">
    <div class="queue-heading"><h2>Up next</h2>${state.queue.length ? `<button class="text-button" data-action="clear-queue">Clear</button>` : ''}</div>
    <div class="queue-current">${art(state.current)}<div><span class="label">${state.playing ? 'Now playing' : 'Paused'}</span>${trackMeta(state.current)}</div></div>
    ${state.queue.length ? `<ol class="queue-list">${state.queue.map((track, i) => `
      <li><button data-action="play-queue" data-index="${i}"><span class="queue-index">${String(i + 1).padStart(2, '0')}</span>
      ${trackMeta(track)}<time>${time(track.duration)}</time></button></li>`).join('')}</ol>` : '<p class="empty">The queue is empty.</p>'}
    ${state.queue.length && state.current.album === 'Night Ferry' ? `
      <div class="queue-source"><span class="label">After this album</span>
        <button data-action="load-playlist" data-index="0">${icon('rules', 17)}<span>Unplayed 70s jazz</span>${icon('chevron', 14)}</button>
      </div>` : ''}
  </aside>`;
}

function albumCards(list) {
  return list.map((item) => `<button class="album-card" data-action="open-album" data-index="${albums.indexOf(item)}">
    ${art(item)}${trackMeta(item, `${item.artist} · ${item.year}`)}
  </button>`).join('');
}

function playlistRows() {
  return playlists.map((item, index) => `<button class="playlist-row" data-action="load-playlist" data-index="${index}">
    <span class="tile-icon">${icon(item.icon, 20)}</span>${trackMeta(item, item.description)}${icon('chevron', 16)}
  </button>`).join('');
}

function home() {
  const featured = albums[0];
  return `<div class="page home-page">
    <div class="page-title"><h1>Home</h1></div>
    <section class="feature" data-enter data-moment="record-art">
      <div class="feature-copy">
        <p class="label">Featured album</p>
        <h2>${featured.title}</h2>
        <p class="feature-artist">${featured.artist}</p>
        <p class="feature-detail">${featured.year} <span>·</span> ${featured.format} <span>·</span> ${ferry.length} tracks</p>
        ${actionButton('Play album', 'open-album', 'play', 'primary', 'data-index="0"')}
      </div>
      ${art(featured, 'feature-art')}
    </section>
    <section class="home-section">
      <div class="section-title"><h2>Recently added</h2>${pageLink('albums', 'All albums', 'arrow', 'section-link')}</div>
      <div class="album-grid home-albums">${albumCards(albums.slice(1, 6))}</div>
    </section>
    <section class="home-section smart-section">
      <div class="section-title"><h2>Smart playlists</h2>${actionButton('New playlist', 'new-playlist', 'plus')}</div>
      <div class="playlist-grid">${playlistRows()}</div>
    </section>
  </div>`;
}

function lyricsContent() {
  if (state.current !== ferry[0]) return '<p class="empty">Lyrics are unavailable for this track.</p>';
  const active = lyricIndex();
  return lyrics.map((line, index) =>
    `<p class="lyric-line${active === index ? ' current' : ''}"${active === index ? ' aria-current="true"' : ''}>${line}</p>`).join('');
}

function lyricIndex() {
  return Math.min(lyrics.length - 1, Math.floor(state.progress / state.current.duration * lyrics.length));
}

function nowPlaying() {
  const current = state.current;
  return `<div class="page now-page">
    <div class="page-title"><h1>Now Playing</h1><span class="quality">${current.format} · ${current.depth}-bit / ${current.rate} kHz</span></div>
    <section class="now-layout" data-enter>
      <div class="now-record">
        ${art(current, 'record-cover')}
        <div class="record-info">
          <div><h2>${safe(current.title)}</h2><p>${safe(current.artist)} · ${safe(current.album)}</p></div>
          ${iconButton('heart', 'Love track', 'love', `aria-pressed="${state.loved.has(currentIndex())}"`)}
        </div>
        <div class="rating" role="group" aria-label="Track rating">${[1, 2, 3, 4, 5].map((n) =>
          `<button aria-label="${n} ${n === 1 ? 'star' : 'stars'}" aria-pressed="${state.rating === n}" class="${n <= state.rating ? 'rated' : ''}" data-action="rate" data-index="${n}">★</button>`).join('')}</div>
      </div>
      <div class="lyrics">
        <h2>${icon('lyrics', 18)} Lyrics</h2>
        <div data-lyrics>${lyricsContent()}</div>
      </div>
    </section>
  </div>`;
}

function filters(view) {
  const isAlbums = view === 'albums';
  return `<div class="filters" aria-label="${isAlbums ? 'Album filters' : 'Song filters'}">
    <label>Genre<select data-filter="${isAlbums ? 'genre' : 'songGenre'}"><option value="">All genres</option>${options(['Jazz', 'Indie', 'Electronic', 'Folk'], isAlbums ? state.genre : state.songGenre)}</select></label>
    ${isAlbums ? `<label>Decade<select data-filter="decade"><option value="">All years</option>${options(['1970s', '2020s'], state.decade)}</select></label>
      <label>Format<select data-filter="format"><option value="">All formats</option>${options(['FLAC', 'ALAC', 'Opus'], state.format)}</select></label>` : ''}
    <label class="check"><input type="checkbox" data-filter="${isAlbums ? 'hiRes' : 'songDepth'}"${(isAlbums ? state.hiRes : state.songDepth) ? ' checked' : ''}> 24-bit only</label>
    ${actionButton('Reset filters', 'reset-filters', '', 'subtle')}
  </div>`;
}

function albumsPage() {
  const list = albums.filter((entry) => (!state.genre || entry.genre === state.genre) &&
    (!state.decade || entry.year - entry.year % 10 === parseInt(state.decade, 10)) &&
    (!state.format || entry.format === state.format) && (!state.hiRes || entry.depth === 24));
  if (state.albumSort === 'Album title') list.sort((a, b) => sortText(a.title, b.title));
  if (state.albumSort === 'Release year') list.sort((a, b) => b.year - a.year);
  return `<div class="page collection-page" data-enter>
    <div class="page-title"><h1>Albums</h1><span class="page-count">${list.length} ${list.length === 1 ? 'album' : 'albums'}</span></div>
    <div class="filter-layout">
      ${filters('albums')}
      <label class="sort-field">Sort by<select data-filter="albumSort">${options(['Recently added', 'Album title', 'Release year'], state.albumSort)}</select></label>
    </div>
    ${list.length ? `<div class="album-grid all-albums">${albumCards(list)}</div>` : '<p class="empty">No albums match these filters.</p>'}
  </div>`;
}

function columnValue(item, column) {
  const values = {
    Title: item.title, Artist: item.artist, Album: item.album, Year: item.year, Genre: item.genre,
    Format: `${item.format} ${item.depth}/${item.rate}`, Time: item.duration, Plays: item.plays,
    Rating: item.rating, 'Sample rate': item.rate,
  };
  return values[column];
}

function songsPage() {
  const visible = ['Title', ...songColumns.filter((column) => state.columns.has(column))];
  const list = songs.filter((item) => (!state.songGenre || item.genre === state.songGenre) && (!state.songDepth || item.depth === 24));
  list.sort((a, b) => {
    const first = columnValue(a, state.songSort);
    const second = columnValue(b, state.songSort);
    return (state.songDescending ? -1 : 1) * (typeof first === 'number' ? first - second : sortText(first, second));
  });
  return `<div class="page collection-page" data-enter>
    <div class="page-title"><h1>Songs</h1><span class="page-count">${list.length} ${list.length === 1 ? 'song' : 'songs'}</span></div>
    <div class="filter-layout">${filters('songs')}
      <details class="columns"><summary class="button">${icon('columns', 18)} Columns ${icon('down', 14)}</summary>
        <div class="column-menu">${['Title', ...songColumns].map((column) => `
          <label class="check"><input type="checkbox" data-column="${column}"${column === 'Title' ? ' checked disabled' : state.columns.has(column) ? ' checked' : ''}> ${column}</label>`).join('')}</div>
      </details>
    </div>
    <div class="table-wrap" tabindex="0" role="region" aria-label="Songs table">
      <table class="songs-table"><thead><tr>${visible.map((column) => `
        <th scope="col"${state.songSort === column ? ` aria-sort="${state.songDescending ? 'descending' : 'ascending'}"` : ''}>
          <button data-action="sort-songs" data-column="${column}">${column}${state.songSort === column ? state.songDescending ? ' ↓' : ' ↑' : ''}</button></th>`).join('')}</tr></thead>
        <tbody>${list.map((item) => `<tr${state.current === item ? ' class="active-song"' : ''}>${visible.map((column) => {
          const value = columnValue(item, column);
          if (column === 'Title') return `<td><button class="table-song" data-action="play-song" data-index="${songs.indexOf(item)}">
            ${art(item)}${safe(item.title)}</button></td>`;
          if (column === 'Time') return `<td class="numeric">${time(value)}</td>`;
          if (column === 'Rating') return `<td class="rating-cell" aria-label="${value} out of 5">${value ? '★'.repeat(value) : '–'}</td>`;
          return `<td>${safe(value)}</td>`;
        }).join('')}</tr>`).join('')}</tbody>
      </table>
    </div>
    ${list.length ? '' : '<p class="empty">No songs match these filters.</p>'}
  </div>`;
}
