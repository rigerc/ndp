'use strict';

const appName = 'Segue';
const logo = '<img class="brand-symbol" src="assets/segue/symbol-small.svg" alt="" width="28" height="26">';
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
  rating: ferry[0].rating, query: location.hash === '#search' ? 'Low Tides' : '', searchType: 'All', searchIndex: 0,
  genre: '', decade: '', format: '', hiRes: false, songGenre: '', songDepth: false,
  albumSort: 'Recently added', songSort: 'Title', songDescending: false,
  columns: new Set(songColumns.filter((column) => column !== 'Sample rate')),
  phoneTab: 'Playlists', phoneQuery: '', phonePanel: '', pairing: false, remoteEnabled: true,
  devices: ["Sam’s phone", 'Kitchen tablet'], desktop: 'studio-desktop', pairingTarget: 'living-room-pc',
  playlistName: 'Unplayed 70s jazz', rules: structuredClone(defaultRules), anyRules: [],
  order: 'Random', limit: 100, visibility: 'Private',
  savedPlaylists: new Map(),
};
const app = document.querySelector('#app');
let renderedCover;

const safe = (value) => String(value ?? '').replace(/[&<>"']/g, (char) => ({
  '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;',
})[char]);
const icon = (name, size = 20) =>
  `<svg width="${size}" height="${size}" viewBox="0 0 24 24" fill="none" stroke="currentColor"
    stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${paths[name]}</svg>`;
const time = (seconds) => `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, '0')}`;
function coverStyle(cover, prefix) {
  const jazz = cover >= 6;
  const index = jazz ? cover - 6 : cover;
  const columns = jazz ? 4 : 3;
  const x = (index % columns) / (columns - 1) * 100;
  const y = index >= columns ? 100 : 0;
  return `--${prefix}-image:var(--${jazz ? 'jazz' : 'record'}-covers);--${prefix}-size:${columns * 100}% 200%;--${prefix}-position:${x}% ${y}%`;
}

function art(item, extra = '', previousCover) {
  const changing = previousCover !== undefined && previousCover !== item.cover;
  const outgoing = changing ? `;${coverStyle(previousCover, 'outgoing')}` : '';
  return `<span class="art ${extra}${changing ? ' art-changing' : ''}" style="${coverStyle(item.cover, 'cover')}${outgoing}" aria-hidden="true"></span>`;
}

const playbackArt = (item, extra = '') => art(item, extra, renderedCover);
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
const playbackFraction = () => state.progress / state.current.duration;
const currentIndex = () => songs.indexOf(state.current);
const desktopView = () => !Object.hasOwn(phoneScreens, state.view);
const sortText = (a, b) => a.localeCompare(b, 'en');
const matches = (value, query) => value.toLocaleLowerCase().includes(query.trim().toLocaleLowerCase());
const say = (text) => { document.querySelector('#announcement').textContent = text; };

function desktopPlaylistLinks() {
  const savedNames = [...state.savedPlaylists.keys()].filter((name) => !playlists.some((playlist) => playlist.title === name));
  return savedNames.map((name) => `<button class="side-link playlist-link" data-action="load-saved" data-value="${safe(name)}">
    ${icon('rules', 17)}<span>${safe(name)}</span></button>`).join('');
}

function sidebar() {
  const links = [['home', 'Home', 'home'], ['albums', 'Albums', 'album'], ['songs', 'Songs', 'music'],
    ['now-playing', 'Now Playing', 'wave']];
  return `<aside class="sidebar">
    <a class="wordmark" href="#home" aria-label="${appName} home">
      <img src="assets/segue/horizontal-on-dark.svg" alt="" width="140" height="49">
    </a>
    <nav aria-label="Library" class="side-group">
      <span class="label">Library</span>
      ${links.map(([route, label, glyph]) => pageLink(route, label, glyph, 'side-link')).join('')}
    </nav>
    <nav aria-label="Smart playlists" class="side-group">
      <div class="side-heading"><span class="label">Smart playlists</span>
        ${iconButton('plus', 'New smart playlist', 'new-playlist')}</div>
      ${playlists.map((playlist, index) => `<button class="side-link playlist-link" data-action="load-playlist" data-index="${index}"${state.view === 'smart-playlist' && state.playlistName === playlist.title ? ' aria-current="page"' : ''}>
        ${icon(playlist.icon, 17)}<span>${playlist.title}</span></button>`).join('')}
      ${desktopPlaylistLinks()}
    </nav>
    <div class="side-bottom">
      ${pageLink('settings', 'Phone remote', 'phone', 'side-link')}
      <div class="sync"><i class="dot"></i><span>Navidrome synced</span></div>
    </div>
  </aside>`;
}

function desktopHeader(view) {
  return `<header class="topbar">
    <div class="compact-brand"><a href="#home" aria-label="${appName} home">${logo}</a></div>
    <div class="breadcrumb"><span>All libraries</span>${icon('chevron', 14)}<span>${desktopScreens[view]}</span></div>
    <div class="top-actions">
      <a class="search-trigger" href="#search">${icon('search', 18)}<span>Search library</span><kbd>Ctrl K</kbd></a>
      ${pageLink('phone-playing', 'Android preview', 'phone', 'button device-link')}
    </div>
  </header>`;
}

function wave(size = 64) {
  const fill = Math.round(playbackFraction() * size);
  return `<div class="wave" data-wave-size="${size}" style="--progress:${playbackFraction() * 100}%">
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
    <a href="#now-playing" class="player-track">${playbackArt(current)}${trackMeta(current, `${current.artist} · ${current.album}`)}</a>
    ${transport()}
    <div class="player-progress"><span class="elapsed">${time(state.progress)}</span>${wave()}<span>${time(current.duration)}</span></div>
    <div class="player-output">${volume()}<span class="output-name">${icon('desktop', 14)} Desk DAC</span></div>
  </footer>`;
}

function queue() {
  return `<aside class="queue" aria-label="Playback queue">
    <div class="queue-heading"><h2>Up next</h2>${state.queue.length ? `<button class="text-button" data-action="clear-queue">Clear</button>` : ''}</div>
    <div class="queue-current">${playbackArt(state.current)}<div><span class="label">${state.playing ? 'Now playing' : 'Paused'}</span>${trackMeta(state.current)}</div></div>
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
    <section class="feature" data-enter>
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
        ${playbackArt(current, 'record-cover')}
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

function searchResults() {
  const match = (...values) => values.some((value) => matches(value, state.query));
  const artistNames = [...new Set(albums.map((item) => item.artist))];
  const groups = {
    Songs: songs.filter((item) => match(item.title, item.album, item.artist)).slice(0, 6)
      .map((item) => ({ item, detail: item.album, action: 'search-song', index: songs.indexOf(item), tail: time(item.duration) })),
    Albums: albums.filter((item) => match(item.title, item.artist)).slice(0, 4)
      .map((item) => ({ item, detail: item.artist, action: 'open-album', index: albums.indexOf(item) })),
    Artists: artistNames.filter((name) => match(name)).slice(0, 4).map((name) => {
      const index = albums.findIndex((item) => item.artist === name);
      return { item: { ...albums[index], title: name }, detail: 'Artist', action: 'open-album', index };
    }),
    Playlists: playlists.filter((item) => match(item.title, item.description))
      .map((item) => ({ item, detail: item.description, action: 'load-playlist', index: playlists.indexOf(item) })),
  };
  let index = 0;
  let markup = '';
  for (const [label, rows] of Object.entries(groups)) {
    if ((state.searchType !== 'All' && state.searchType !== label) || !rows.length) continue;
    markup += `<section class="search-group"><h3>${label}</h3>${rows.map((entry) => `
      <button class="search-row" data-result="${index++}" data-action="${entry.action}" data-index="${entry.index}">
        ${entry.item.icon ? `<span class="tile-icon">${icon(entry.item.icon, 18)}</span>` : art(entry.item)}
        ${trackMeta(entry.item, entry.detail)}<span>${entry.tail ?? '↗'}</span>
      </button>`).join('')}</section>`;
  }
  return markup || '<p class="empty">No results match your search.</p>';
}

function searchDialog() {
  return `<dialog class="search-dialog" aria-labelledby="search-title">
    <h2 class="sr-only" id="search-title">Search the library</h2>
    <div class="search-field">${icon('search', 24)}
      <input type="search" aria-label="Search tracks, albums, artists, and playlists" placeholder="Search the library" value="${safe(state.query)}" data-input="search" autofocus>
      ${iconButton('close', 'Close search', 'close-search')}
    </div>
    <div class="tabs search-tabs" role="group" aria-label="Result type">${['All', 'Songs', 'Albums', 'Artists', 'Playlists'].map((tab) =>
      `<button data-action="search-type" data-value="${tab}" aria-pressed="${state.searchType === tab}">${tab}</button>`).join('')}</div>
    <div class="search-results">${searchResults()}</div>
    <div class="search-help"><span><kbd>↑</kbd> <kbd>↓</kbd> Move</span><span><kbd>Enter</kbd> Play</span>
      <span><kbd>Ctrl ↵</kbd> Play next</span><span><kbd>Shift ↵</kbd> Add to queue</span></div>
  </dialog>`;
}

function matchesRule(item, rule) {
  const fields = { Genre: item.genre, Year: item.year, 'Play count': item.plays, Rating: item.rating,
    'Album loved': songs.some((song, index) => song.album === item.album && state.loved.has(index)) ? 'Yes' : 'No' };
  const actual = fields[rule.field];
  const value = rule.value.trim();
  if (!value) return false;
  if (rule.op === 'is in the range') {
    const [min, max] = value.match(/\d+/g)?.map(Number) ?? [];
    return actual >= min && actual <= max;
  }
  if (rule.op === 'is less than') return actual < Number(value);
  if (rule.op === 'is greater than') return actual > Number(value);
  if (rule.op === 'is not') return String(actual).toLowerCase() !== value.toLowerCase();
  return String(actual).toLowerCase() === value.toLowerCase();
}

function ruleRows(rules, group) {
  return rules.map((rule, index) => `<div class="rule-row" data-group="${group}" data-index="${index}">
    <select aria-label="${group} rule ${index + 1} field" data-rule="field">${options(Object.keys(ruleOptions), rule.field)}</select>
    <select aria-label="${group} rule ${index + 1} condition" data-rule="op">${options(ruleOptions[rule.field], rule.op)}</select>
    <input aria-label="${group} rule ${index + 1} value" data-rule="value" value="${safe(rule.value)}">
    ${iconButton('close', 'Remove rule', 'remove-rule')}
  </div>`).join('');
}

function playlistPreview() {
  const list = songs.filter((item) => state.rules.every((rule) => matchesRule(item, rule)) &&
    (!state.anyRules.length || state.anyRules.some((rule) => matchesRule(item, rule))));
  if (state.order === 'Title') list.sort((a, b) => sortText(a.title, b.title));
  if (state.order === 'Newest first') list.sort((a, b) => b.year - a.year);
  if (state.order === 'Random') list.sort((a, b) => (a.duration % 17) - (b.duration % 17));
  return `<p class="match-count">${list.length} ${list.length === 1 ? 'song matches' : 'songs match'}</p>
    ${list.length ? `<ol class="preview-list">${list.slice(0, Math.min(state.limit, 7)).map((item) => `
      <li><button data-action="play-song" data-index="${songs.indexOf(item)}">${art(item)}${trackMeta(item, item.artist)}<time>${time(item.duration)}</time></button></li>`).join('')}</ol>` :
    '<p class="empty">Change a rule to find matching songs.</p>'}`;
}

function smartPlaylist() {
  return `<div class="page collection-page" data-enter>
    <div class="page-title"><h1>Smart playlist</h1>${actionButton('Save playlist', 'save-playlist', 'check', 'primary')}</div>
    <div class="editor-layout">
      <section class="editor panel" aria-label="Playlist rules">
        <label class="stack-label">Playlist name<input data-field="playlistName" value="${safe(state.playlistName)}" maxlength="80"></label>
        <div class="rule-block"><h2>Match all rules</h2>${ruleRows(state.rules, 'rules')}
          ${actionButton('Add rule', 'add-rule', 'plus', '', 'data-group="rules"')}</div>
        ${state.anyRules.length ? `<div class="rule-block nested-rules"><h2>Match any rule in this group</h2>${ruleRows(state.anyRules, 'anyRules')}
          ${actionButton('Add rule', 'add-rule', 'plus', '', 'data-group="anyRules"')}</div>` :
          actionButton('Add rule group', 'add-rule', 'plus', 'subtle', 'data-group="anyRules"')}
        <div class="editor-fields">
          <label class="stack-label">Sort by<select data-field="order">${options(['Random', 'Title', 'Newest first'], state.order)}</select></label>
          <label class="stack-label">Song limit<input type="number" min="1" max="500" data-field="limit" value="${state.limit}"></label>
          <label class="stack-label">Visibility<select data-field="visibility">${options(['Private', 'Public'], state.visibility)}</select></label>
        </div>
        <p class="help">Navidrome evaluates saved rules for every client.</p>
      </section>
      <section class="preview panel"><h2>Live preview</h2><p class="help">Matches from the local library</p>
        <div id="playlist-preview" aria-live="polite">${playlistPreview()}</div></section>
    </div>
  </div>`;
}

function settingsPage() {
  return `<div class="page settings-page" data-enter>
    <div class="page-title"><h1>Phone remote</h1><label class="check setting-toggle"><input data-filter="remoteEnabled" type="checkbox"${state.remoteEnabled ? ' checked' : ''}> Enable remote</label></div>
    <p class="intro">Control this ${appName} player from an Android phone on the same network.</p>
    <div class="settings-grid">
      <section class="panel pair-panel">
        <h2>Pair a phone</h2>
        ${state.remoteEnabled ? `<div class="pairing-layout">
          <img class="qr" src="assets/demo-pairing.svg" alt="Demo pairing QR code for studio-desktop" width="172" height="172">
          <div class="pair-instructions"><ol><li>Open <strong>Add a desktop</strong> in ${appName} for Android.</li>
            <li>Scan this code or enter the six digits.</li></ol>
            <span class="pair-code">482 913</span>
            ${pageLink('phone-pair', 'Open Android pairing', 'arrow', 'section-link')}
          </div></div>
          <p class="pair-status"><i class="dot"></i> Visible as <strong>studio-desktop</strong></p>` : '<p class="empty">Enable the remote to show a pairing code.</p>'}
      </section>
      <section class="panel devices-panel">
        <h2>Paired devices</h2>
        ${state.devices.length ? state.devices.map((name, index) => `<div class="device-row">
          <span class="tile-icon">${icon('phone', 20)}</span><div><strong>${safe(name)}</strong>
          <small>${name === 'Kitchen tablet' ? 'Last seen 2 days ago' : state.remoteEnabled ? 'Connected now' : 'Offline'}</small></div>
          <button type="button" class="text-button" data-action="revoke" data-index="${index}" aria-label="Revoke ${safe(name)}">Revoke</button>
        </div>`).join('') : '<p class="empty">No phones are paired.</p>'}
      </section>
    </div>
  </div>`;
}

function phoneHeader() {
  return `<header class="phone-header" aria-label="${appName} for Android">
      <div class="phone-brand">
        ${logo}
        ${state.view === 'phone-pair' ? pageLink('phone-library', 'Back to library', 'back', 'compact-link') :
          `<div class="phone-host"><div><span class="label">${state.remoteEnabled ? 'Connected to' : 'Remote disabled'}</span>
            <strong>${safe(state.desktop)}</strong></div>${state.remoteEnabled ? '<i class="dot"></i>' : ''}</div>`}
      </div>
      ${pageLink('home', 'Desktop preview', 'desktop', 'compact-link')}
  </header>`;
}

function phoneNav() {
  return `<nav class="phone-tabs" aria-label="Android remote">
    ${pageLink('phone-playing', 'Now playing', 'wave')}${pageLink('phone-library', 'Library', 'library')}${pageLink('phone-pair', 'Devices', 'phone')}
  </nav>`;
}

function phonePlaying() {
  const current = state.current;
  return `<div class="phone-content phone-playing" data-enter>
    <h1 class="sr-only">Now playing</h1>
    ${playbackArt(current, 'phone-cover')}
    <div class="phone-track-title"><div><h2>${safe(current.title)}</h2><p>${safe(current.artist)} · ${safe(current.album)}</p></div>
      ${iconButton('heart', 'Love track', 'love', `aria-pressed="${state.loved.has(currentIndex())}"`)}</div>
    <div class="phone-progress">${wave(56)}<div><span class="elapsed">${time(state.progress)}</span><span>${time(current.duration)}</span></div></div>
    ${transport()}
    <div class="phone-volume"><span>Desktop volume</span>${volume()}</div>
    <div class="phone-actions">${actionButton('Queue', 'phone-panel', 'queue', '', `data-value="queue" aria-pressed="${state.phonePanel === 'queue'}"`)}
      ${actionButton('Lyrics', 'phone-panel', 'lyrics', '', `data-value="lyrics" aria-pressed="${state.phonePanel === 'lyrics'}"`)}</div>
    ${state.phonePanel ? `<section class="phone-extra" aria-label="${state.phonePanel === 'queue' ? 'Upcoming tracks' : 'Track lyrics'}">
      ${state.phonePanel === 'queue' ? queue() : `<h2>Lyrics</h2><div data-lyrics>${lyricsContent()}</div>`}</section>` : ''}
  </div>`;
}

function phoneLibraryResults() {
  const query = state.phoneQuery;
  const list = albums.filter((item) => matches(item.title, query) || matches(item.artist, query));
  if (state.phoneTab === 'Artists') {
    const names = [...new Set(list.map((item) => item.artist))];
    return `<h2>Artists</h2>${names.map((name) => {
      const index = albums.findIndex((item) => item.artist === name);
      return `<button class="playlist-row" data-action="open-album" data-index="${index}">
        ${art(albums[index])}<span>${safe(name)}</span>${icon('chevron', 16)}</button>`;
    }).join('') || '<p class="empty">No artists match.</p>'}`;
  }
  if (state.phoneTab === 'Albums') {
    return `<h2>Albums</h2>${list.length ? `<div class="album-grid">${albumCards(list)}</div>` : '<p class="empty">No albums match.</p>'}`;
  }
  const found = playlists.map((item, index) => ({ ...item, index }))
    .filter((item) => matches(item.title, query) || matches(item.description, query));
  return `<h2>Smart playlists</h2>${found.map((item) => `<button class="playlist-row" data-action="phone-playlist" data-index="${item.index}">
      <span class="tile-icon">${icon(item.icon, 20)}</span>${trackMeta(item, item.description)}${icon('chevron', 16)}</button>`).join('') || '<p class="empty">No playlists match.</p>'}
    ${query ? '' : `<h2 class="phone-recent">Recently added</h2><div class="album-grid">${albumCards(albums.slice(0, 3))}</div>`}`;
}

function phoneLibrary() {
  return `<div class="phone-content phone-library" data-enter>
    <h1>Library</h1>
    <label class="phone-search">${icon('search', 19)}<input type="search" aria-label="Search the desktop library" placeholder="Search desktop library" value="${safe(state.phoneQuery)}" data-input="phone-search"></label>
    <div class="tabs library-tabs" role="group" aria-label="Browse library">${['Playlists', 'Albums', 'Artists'].map((tab) =>
      `<button data-action="phone-tab" data-value="${tab}" aria-pressed="${state.phoneTab === tab}">${tab}</button>`).join('')}</div>
    <div class="phone-results">${phoneLibraryResults()}</div>
  </div>`;
}

function phonePair() {
  return `<div class="phone-content phone-pair" data-enter>
    <h1>Add a desktop</h1><p class="intro">On your ${appName} desktop, open <strong>Phone remote</strong> and scan the pairing code.</p>
    <div class="scan-panel" aria-label="Demo scanner">
      <div class="scan-frame">${icon('camera', 34)}</div>
      ${actionButton('Try demo scan', 'show-pair-code', 'camera', 'primary', 'data-host="studio-desktop" data-fill="true"')}
    </div>
    ${state.pairing ? `<form class="pair-form" id="pair-form">
      <label class="stack-label">Pairing code for ${safe(state.pairingTarget)}<input name="code" inputmode="numeric" pattern="[0-9 ]{6,7}" maxlength="7" autocomplete="off" required></label>
      <button type="submit" class="button primary">Pair desktop</button><p class="form-error" role="alert"></p>
      </form>` : actionButton('Enter pairing code', 'show-pair-code', '', 'subtle', 'data-host="studio-desktop"')}
    <section class="network"><h2>On this network</h2>
      ${['studio-desktop', 'living-room-pc'].map((host) => `<div class="device-row"><span class="tile-icon">${icon('desktop', 20)}</span>
        <div><strong>${host}</strong><small>${state.desktop === host ? 'Paired · connected' : 'Ready to pair'}</small></div>
        ${state.desktop === host ? '<i class="dot"></i>' : actionButton('Pair', 'show-pair-code', '', '', `data-host="${host}"`)}</div>`).join('')}
    </section>
  </div>`;
}

function phoneShell() {
  const current = state.current;
  const views = { 'phone-playing': phonePlaying, 'phone-library': phoneLibrary, 'phone-pair': phonePair };
  return `<div class="phone-stage"><div class="phone-shell">
    ${phoneHeader()}
    <main id="content" class="phone-main" tabindex="-1">${views[state.view]()}</main>
    ${state.view === 'phone-library' ? `<div class="mini-player">
      <a href="#phone-playing">${playbackArt(current)}${trackMeta(current, `On ${state.desktop}`)}</a>
      ${iconButton(playIcon(), playLabel(), 'toggle-play')}</div>` : ''}
    ${phoneNav()}
  </div></div>`;
}

function desktopShell() {
  const views = { home, 'now-playing': nowPlaying, albums: albumsPage, songs: songsPage,
    'smart-playlist': smartPlaylist, settings: settingsPage };
  const view = state.view === 'search' ? searchReturn : state.view;
  const showQueue = view === 'home' || view === 'now-playing';
  return `<div class="desktop-shell${showQueue ? ' with-queue' : ''}">
    ${sidebar()}${desktopHeader(view)}
    <div class="workspace">
      <main id="content" class="desktop-main" tabindex="-1">${(views[view] ?? home)()}</main>
      ${showQueue ? queue() : ''}
    </div>
    ${player()}
    ${state.view === 'search' ? searchDialog() : ''}
  </div>`;
}

let searchReturn = 'home';

function render({ navigate = false, focus = null } = {}) {
  const oldMain = app.querySelector('main');
  const scrolled = navigate ? 0 : oldMain?.scrollTop ?? 0;
  const columnOpen = !navigate && app.querySelector('.columns')?.open;
  app.dataset.screen = state.view;
  app.toggleAttribute('data-entering', navigate);
  app.innerHTML = desktopView() ? desktopShell() : phoneShell();
  renderedCover = state.current.cover;
  app.querySelector('main').scrollTop = scrolled;
  if (columnOpen && app.querySelector('.columns')) app.querySelector('.columns').open = true;

  const dialog = app.querySelector('.search-dialog');
  if (dialog) {
    dialog.showModal();
    dialog.addEventListener('cancel', (event) => {
      event.preventDefault();
      go(searchReturn);
    });
    syncSearchSelection();
  } else if (focus) {
    app.querySelector(focus)?.focus({ preventScroll: true });
  }
  document.title = `${screens[state.view]} · ${appName}`;
}

function syncSearchSelection(scroll = false) {
  const results = [...app.querySelectorAll('[data-result]')];
  state.searchIndex = Math.max(0, Math.min(results.length - 1, state.searchIndex));
  results.forEach((result, index) => result.classList.toggle('selected', index === state.searchIndex));
  if (scroll) results[state.searchIndex]?.scrollIntoView({ block: 'nearest' });
}

function updateRoute() {
  if (location.hash === '#content') return;
  const next = Object.hasOwn(screens, location.hash.slice(1)) ? location.hash.slice(1) : 'home';
  const previous = state.view;
  if (next === 'search' && previous !== 'search' && desktopView()) searchReturn = previous;
  state.view = next;
  window.scrollTo(0, 0);
  render({ navigate: true, focus: previous === 'search' ? '.search-trigger' : null });
}

function go(route) {
  if (location.hash === `#${route}`) {
    render();
  } else {
    location.hash = route;
  }
}

function startTrack(item, rewind = true) {
  if (!item) return;
  if (state.current !== item) {
    state.history.push(state.current);
    state.current = item;
  }
  state.progress = rewind ? 0 : state.progress;
  state.rating = item.rating;
  state.playing = true;
  say(`Playing ${item.title}`);
}

function playNext() {
  if (!state.queue.length) {
    state.playing = state.repeat;
    state.progress = state.repeat ? 0 : state.current.duration;
    return;
  }
  const index = state.shuffle ? Math.floor(Math.random() * state.queue.length) : 0;
  startTrack(state.queue.splice(index, 1)[0]);
}

function openAlbum(index) {
  const item = albums[index];
  const tracks = songs.filter((song) => song.album === item.title);
  if (!tracks.length) {
    say(`No tracks are available for ${item.title}.`);
    return;
  }
  startTrack(tracks[0]);
  state.queue = tracks.slice(1);
  go(desktopView() ? 'now-playing' : 'phone-playing');
}

function loadPlaylist(index) {
  state.playlistName = playlists[index].title;
  const saved = state.savedPlaylists.get(state.playlistName);
  if (saved) {
    Object.assign(state, structuredClone(saved));
    return;
  }
  state.rules = index === 0 ? structuredClone(defaultRules) : index === 1 ?
    [{ field: 'Year', op: 'is in the range', value: '2024–2025' }] :
    [{ field: 'Album loved', op: 'is', value: 'Yes' }];
  state.anyRules = [];
  state.order = index === 1 ? 'Newest first' : 'Random';
  state.limit = index === 2 ? 50 : 100;
  state.visibility = 'Private';
}

function filterUpdate(element) {
  const key = element.dataset.filter;
  const focus = `[data-filter="${key}"]`;
  state[key] = element.type === 'checkbox' ? element.checked : element.value;
  render({ focus });
}

function updateRange(element) {
  if (element.dataset.input === 'seek') {
    state.progress = Number(element.value);
    syncProgress();
  } else {
    state.volume = Number(element.value);
    app.querySelectorAll('.volume input').forEach((input) => {
      input.style.setProperty('--value', `${state.volume}%`);
      input.value = state.volume;
    });
    app.querySelectorAll('.volume-value').forEach((label) => { label.textContent = `${state.volume}%`; });
  }
}

function syncProgress() {
  app.querySelectorAll('.elapsed').forEach((label) => { label.textContent = time(state.progress); });
  app.querySelectorAll('.wave').forEach((element) => {
    element.querySelector('input').value = state.progress;
    const fraction = playbackFraction();
    element.style.setProperty('--progress', `${fraction * 100}%`);
    const heard = Math.round(fraction * Number(element.dataset.waveSize));
    element.querySelectorAll('i').forEach((bar, index) => bar.classList.toggle('heard', index < heard));
  });
  const active = lyricIndex();
  app.querySelectorAll('.lyric-line').forEach((line, index) => {
    line.classList.toggle('current', index === active);
    if (index === active) line.setAttribute('aria-current', 'true');
    else line.removeAttribute('aria-current');
  });
}

function refreshPlaylistPreview() {
  const preview = document.querySelector('#playlist-preview');
  if (preview) preview.innerHTML = playlistPreview();
}

app.addEventListener('click', (event) => {
  const button = event.target.closest('[data-action]');
  const action = button?.dataset.action;
  if (!action) return;
  const index = Number(button.dataset.index);
  const value = button.dataset.value;
  let focus = `[data-action="${action}"]${value ? `[data-value="${CSS.escape(value)}"]` : ''}`;

  switch (action) {
    case 'open-album': openAlbum(index); return;
    case 'close-search': go(searchReturn); return;
    case 'toggle-play':
      state.playing = !state.playing;
      if (state.playing && state.progress >= state.current.duration) state.progress = 0;
      break;
    case 'next': playNext(); break;
    case 'previous': {
      if (state.progress < 4 && state.history.length) {
        const previous = state.history.pop();
        state.queue.unshift(state.current);
        state.current = previous;
        state.rating = previous.rating;
      }
      state.progress = 0;
      break;
    }
    case 'shuffle': state.shuffle = !state.shuffle; break;
    case 'repeat': state.repeat = !state.repeat; break;
    case 'love':
      if (state.loved.has(currentIndex())) state.loved.delete(currentIndex());
      else state.loved.add(currentIndex());
      break;
    case 'rate':
      state.rating = state.rating === index ? 0 : index;
      state.current.rating = state.rating;
      focus += `[data-index="${index}"]`;
      break;
    case 'clear-queue': state.queue = []; say('Queue cleared'); break;
    case 'play-queue': startTrack(state.queue.splice(index, 1)[0]); break;
    case 'play-song': startTrack(songs[index]); focus += `[data-index="${index}"]`; break;
    case 'search-song': {
      const song = songs[index];
      if (event.ctrlKey || event.metaKey || event.shiftKey) {
        if (event.shiftKey) state.queue.push(song);
        else state.queue.unshift(song);
        say(`Added ${song.title} to the queue`);
        return;
      }
      startTrack(song);
      go('now-playing');
      return;
    }
    case 'search-type':
      state.searchType = value;
      state.searchIndex = 0;
      render();
      return;
    case 'reset-filters':
      Object.assign(state, { genre: '', decade: '', format: '', hiRes: false, songGenre: '', songDepth: false });
      break;
    case 'sort-songs':
      state.songDescending = state.songSort === button.dataset.column && !state.songDescending;
      state.songSort = button.dataset.column;
      focus += `[data-column="${state.songSort}"]`;
      break;
    case 'new-playlist':
      state.playlistName = '';
      state.rules = [{ field: 'Genre', op: 'is', value: '' }];
      state.anyRules = [];
      state.order = 'Random';
      state.limit = 100;
      state.visibility = 'Private';
      go('smart-playlist');
      app.querySelector('[data-field="playlistName"]')?.focus();
      return;
    case 'load-playlist':
      loadPlaylist(index);
      go('smart-playlist');
      return;
    case 'load-saved':
      Object.assign(state, structuredClone(state.savedPlaylists.get(value)));
      go('smart-playlist');
      return;
    case 'phone-playlist': {
      const tracks = index === 0 ? songs.filter((song) => defaultRules.every((rule) => matchesRule(song, rule))) : index === 1 ?
        songs.filter((song) => song.year >= 2024) : songs.filter((_, n) => state.loved.has(n));
      if (!tracks.length) {
        say('No tracks match this playlist.');
        return;
      }
      startTrack(tracks[0]);
      state.queue = tracks.slice(1);
      go('phone-playing');
      return;
    }
    case 'add-rule': {
      const group = state[button.dataset.group];
      group.push(button.dataset.group === 'anyRules' ?
        { field: 'Rating', op: 'is greater than', value: '3' } :
        { field: 'Genre', op: 'is', value: '' });
      focus = `[data-group="${button.dataset.group}"][data-index="${group.length - 1}"] input`;
      break;
    }
    case 'remove-rule': {
      const row = button.closest('.rule-row');
      state[row.dataset.group].splice(Number(row.dataset.index), 1);
      focus = `[data-action="add-rule"][data-group="${row.dataset.group}"]`;
      break;
    }
    case 'save-playlist': {
      const input = app.querySelector('[data-field="playlistName"]');
      if (!state.playlistName.trim()) {
        input.setCustomValidity('Enter a playlist name.');
        input.reportValidity();
        return;
      }
      state.playlistName = state.playlistName.trim();
      const { playlistName, rules, anyRules, order, limit, visibility } = state;
      state.savedPlaylists.set(playlistName, structuredClone({ playlistName, rules, anyRules, order, limit, visibility }));
      render({ focus: '[data-action="save-playlist"]' });
      app.querySelector('[data-action="save-playlist"]').innerHTML = `${icon('check', 18)}Saved in preview`;
      say(`${state.playlistName} saved for this preview`);
      return;
    }
    case 'revoke': say(`${state.devices.splice(index, 1)[0]} removed`); break;
    case 'phone-tab': state.phoneTab = value; break;
    case 'phone-panel': state.phonePanel = state.phonePanel === value ? '' : value; break;
    case 'show-pair-code':
      state.pairing = true;
      state.pairingTarget = button.dataset.host;
      render();
      if (button.dataset.fill) app.querySelector('#pair-form input').value = '482913';
      app.querySelector('#pair-form input').focus();
      return;
    default: return;
  }
  render({ focus });
});

app.addEventListener('input', ({ target }) => {
  if (target.dataset.input === 'seek' || target.dataset.input === 'volume') {
    updateRange(target);
  } else if (target.dataset.input === 'search') {
    state.query = target.value;
    state.searchIndex = 0;
    app.querySelector('.search-results').innerHTML = searchResults();
    syncSearchSelection();
  } else if (target.dataset.input === 'phone-search') {
    state.phoneQuery = target.value;
    app.querySelector('.phone-results').innerHTML = phoneLibraryResults();
  } else if (target.dataset.rule === 'value') {
    const row = target.closest('.rule-row');
    state[row.dataset.group][row.dataset.index].value = target.value;
    refreshPlaylistPreview();
  } else if (target.dataset.field === 'playlistName') {
    state.playlistName = target.value;
    target.setCustomValidity('');
    const save = app.querySelector('[data-action="save-playlist"]');
    save.innerHTML = `${icon('check', 18)}Save playlist`;
  }
});

app.addEventListener('change', ({ target }) => {
  if (target.dataset.filter) filterUpdate(target);
  if (target.matches('input[data-column]')) {
    if (target.checked) state.columns.add(target.dataset.column);
    else state.columns.delete(target.dataset.column);
    render({ focus: `input[data-column="${target.dataset.column}"]` });
  }
  if (target.matches('select[data-rule]')) {
    const row = target.closest('.rule-row');
    const rule = state[row.dataset.group][row.dataset.index];
    rule[target.dataset.rule] = target.value;
    if (target.dataset.rule === 'field') {
      rule.op = ruleOptions[rule.field][0];
      rule.value = '';
      render({ focus: `[data-group="${row.dataset.group}"][data-index="${row.dataset.index}"] select[data-rule="field"]` });
    } else refreshPlaylistPreview();
  }
  if (['order', 'limit', 'visibility'].includes(target.dataset.field)) {
    const key = target.dataset.field;
    state[key] = key === 'limit' ? Math.min(500, Math.max(1, Number(target.value))) : target.value;
    target.value = state[key];
    refreshPlaylistPreview();
  }
});

app.addEventListener('submit', (event) => {
  if (event.target.id !== 'pair-form') return;
  event.preventDefault();
  const code = new FormData(event.target).get('code').replaceAll(' ', '');
  if (code !== '482913') {
    event.target.querySelector('.form-error').textContent = 'This code does not match. Use 482 913 from the desktop preview.';
    return;
  }
  state.desktop = state.pairingTarget;
  state.pairing = false;
  if (!state.devices.includes("Sam’s phone")) state.devices.unshift("Sam’s phone");
  say(`Paired with ${state.desktop}`);
  go('phone-playing');
});

document.addEventListener('keydown', (event) => {
  if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'k' && desktopView()) {
    event.preventDefault();
    go('search');
    return;
  }
  if (state.view !== 'search') return;
  if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
    event.preventDefault();
    state.searchIndex += event.key === 'ArrowDown' ? 1 : -1;
    syncSearchSelection(true);
  }
  if (event.key === 'Enter' && event.target.matches('input[data-input="search"]')) {
    event.preventDefault();
    const result = app.querySelector(`[data-result="${state.searchIndex}"]`);
    result?.dispatchEvent(new MouseEvent('click', { bubbles: true, ctrlKey: event.ctrlKey,
      metaKey: event.metaKey, shiftKey: event.shiftKey }));
  }
});

window.addEventListener('hashchange', updateRoute);
updateRoute();
setInterval(() => {
  if (!state.playing) return;
  if (state.progress >= state.current.duration) {
    const current = state.current;
    playNext();
    if (current !== state.current || !state.playing) render();
  } else state.progress += 1;
  syncProgress();
}, 1000);
