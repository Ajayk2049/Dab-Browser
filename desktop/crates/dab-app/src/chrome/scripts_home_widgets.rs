pub const SCRIPTS_HOME_WIDGETS: &str = r##"
  /* ── Start Page Widgets: IP Weather + Privacy Report ─────────────── */
  const WEATHER_CACHE_KEY = 'dab_weather_cache_v1';
  const WEATHER_TTL_MS = 30 * 60 * 1000;
  let weatherFetching = false;

  function weatherMetaFromCode(code) {
    const c = Number(code);
    if (c === 0) return { label: 'Clear', icon: 'sun' };
    if (c >= 1 && c <= 3) return { label: 'Partly cloudy', icon: 'cloud' };
    if (c === 45 || c === 48) return { label: 'Fog', icon: 'cloud' };
    if ((c >= 51 && c <= 67) || (c >= 80 && c <= 82)) return { label: 'Rain', icon: 'cloud-rain' };
    if (c >= 71 && c <= 77) return { label: 'Snow', icon: 'cloud' };
    if (c >= 95) return { label: 'Storm', icon: 'cloud-rain' };
    return { label: 'Weather', icon: 'sun' };
  }

  function formatWidgetDay(ts) {
    const d = ts ? new Date(ts) : new Date();
    const weekday = d.toLocaleDateString([], { weekday: 'long' });
    const dd = String(d.getDate()).padStart(2, '0');
    const mm = String(d.getMonth() + 1).padStart(2, '0');
    return `${weekday}, ${dd}-${mm}`;
  }

  function formatWidgetTime(ts) {
    const d = ts ? new Date(ts) : new Date();
    return d.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit', hour12: false });
  }

  function renderWeatherWidget(data) {
    const cityEl = $('hwCity');
    const dayEl = $('hwDay');
    const tempEl = $('hwTemp');
    const icoEl = $('hwWeatherIcon');
    const feelsEl = $('hwFeels');
    const rainEl = $('hwRain');
    const windEl = $('hwWind');
    const updEl = $('hwUpdated');
    if (!cityEl || !tempEl) return;
    if (!data) return;
    const meta = weatherMetaFromCode(data.code);
    cityEl.textContent = data.city || 'Your location';
    if (dayEl) dayEl.textContent = formatWidgetDay(data.fetchedAt);
    tempEl.textContent = `${Math.round(data.temp)}°C`;
    if (icoEl) icoEl.innerHTML = ph(meta.icon, 30);
    if (feelsEl) feelsEl.textContent = `${Math.round(data.feels)}°C`;
    if (rainEl) rainEl.textContent = `${(Number(data.rain) || 0).toFixed(1)} mm`;
    if (windEl) windEl.textContent = `${(Number(data.wind) || 0).toFixed(1)} m/s`;
    if (updEl) updEl.textContent = `Updated at ${formatWidgetTime(data.fetchedAt)}`;
  }

  async function detectLocationAndWeather(force = false) {
    if (weatherFetching) return;
    if (!force) {
      try {
        const cached = JSON.parse(localStorage.getItem(WEATHER_CACHE_KEY) || 'null');
        if (cached && Date.now() - cached.fetchedAt < WEATHER_TTL_MS) {
          renderWeatherWidget(cached);
          return;
        }
      } catch (_) {}
    }
    weatherFetching = true;
    const dayEl = $('hwDay');
    if (dayEl && !dayEl.textContent) dayEl.textContent = formatWidgetDay();
    try {
      let loc = null;
      try {
        const r = await fetch('https://ipapi.co/json/');
        if (r.ok) {
          const j = await r.json();
          if (typeof j.latitude === 'number' && typeof j.longitude === 'number') {
            loc = { city: j.city || j.region || 'Local', lat: j.latitude, lon: j.longitude };
          }
        }
      } catch (_) {}
      if (!loc) {
        const r2 = await fetch('https://get.geojs.io/v1/ip/geo.json');
        if (r2.ok) {
          const j2 = await r2.json();
          const lat = parseFloat(j2.latitude);
          const lon = parseFloat(j2.longitude);
          if (!Number.isNaN(lat) && !Number.isNaN(lon)) {
            loc = { city: j2.city || j2.region || 'Local', lat, lon };
          }
        }
      }
      if (!loc) throw new Error('Location unavailable');
      const wUrl = `https://api.open-meteo.com/v1/forecast?latitude=${loc.lat}&longitude=${loc.lon}&current=temperature_2m,apparent_temperature,precipitation,weather_code,wind_speed_10m&wind_speed_unit=ms`;
      const wr = await fetch(wUrl);
      if (!wr.ok) throw new Error('Weather unavailable');
      const wj = await wr.json();
      const cur = wj.current || {};
      const payload = {
        city: loc.city,
        temp: Number(cur.temperature_2m) || 0,
        feels: Number(cur.apparent_temperature ?? cur.temperature_2m) || 0,
        rain: Number(cur.precipitation) || 0,
        wind: Number(cur.wind_speed_10m) || 0,
        code: Number(cur.weather_code) || 0,
        fetchedAt: Date.now()
      };
      try { localStorage.setItem(WEATHER_CACHE_KEY, JSON.stringify(payload)); } catch (_) {}
      renderWeatherWidget(payload);
    } catch (_) {
      const cityEl = $('hwCity');
      if (cityEl && cityEl.textContent === 'Detecting…') cityEl.textContent = 'Unavailable';
      const updEl = $('hwUpdated');
      if (updEl) updEl.textContent = 'Retry later';
    } finally {
      weatherFetching = false;
    }
  }

  function formatSavedBandwidth(blocked) {
    const kb = (Number(blocked) || 0) * 52;
    if (kb >= 1024 * 1024) return `${(kb / (1024 * 1024)).toFixed(1)} GB`;
    if (kb >= 1024) return `${(kb / 1024).toFixed(1)} MB`;
    return `${Math.round(kb)} KB`;
  }

  function formatSavedTime(blocked) {
    const secs = (Number(blocked) || 0) * 0.05;
    if (secs >= 3600) return `${(secs / 3600).toFixed(1)} h`;
    if (secs >= 60) return `${Math.round(secs / 60)} min`;
    return `${secs < 10 && secs > 0 ? secs.toFixed(1) : Math.round(secs)} s`;
  }

  function renderPrivacyWidget(state) {
    if (!state) return;
    const blocked = Number(state.blocked_count) || 0;
    const rules = Number(state.adblock_rules) || 0;
    const statusEl = $('hwShieldStatus');
    const countEl = $('hwPrivBlocked');
    const rulesEl = $('hwPrivRules');
    const bwEl = $('hwPrivBandwidth');
    const timeEl = $('hwPrivTime');
    if (countEl) countEl.textContent = formatCount(blocked);
    if (rulesEl) rulesEl.textContent = formatCount(rules);
    if (bwEl) bwEl.textContent = formatSavedBandwidth(blocked);
    if (timeEl) timeEl.textContent = formatSavedTime(blocked);
    if (statusEl) statusEl.textContent = state.adblock_enabled ? 'Shields active' : 'Shields paused';
  }

  function initHomeWidgets() {
    detectLocationAndWeather(false);
  }
"##;
