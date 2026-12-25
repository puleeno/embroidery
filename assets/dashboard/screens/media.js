import { escapeHtml, formatBytes, formatDate } from '../core/dom.js';

const MAX_UPLOAD_BYTES = 8 * 1024 * 1024;
const ACCEPTED_TYPES = ['image/png', 'image/jpeg', 'image/jpg', 'image/gif', 'image/webp'];
const UPLOAD_ACCEPT = ACCEPTED_TYPES.join(',');

function readAsDataUrl(file) {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = () => resolve(String(reader.result || ''));
    reader.onerror = () => reject(new Error('Could not read file: ' + file.name));
    reader.readAsDataURL(file);
  });
}

function readImageSize(file) {
  return new Promise((resolve) => {
    const url = URL.createObjectURL(file);
    const img = new Image();
    img.onload = () => {
      resolve({ width: img.naturalWidth, height: img.naturalHeight });
      URL.revokeObjectURL(url);
    };
    img.onerror = () => {
      resolve(null);
      URL.revokeObjectURL(url);
    };
    img.src = url;
  });
}

function typeLabel(mime) {
  const m = String(mime || '').toLowerCase();
  if (m === 'image/jpeg' || m === 'image/jpg') return 'JPEG image';
  if (m === 'image/png') return 'PNG image';
  if (m === 'image/gif') return 'GIF image';
  if (m === 'image/webp') return 'WebP image';
  if (m === 'image/svg+xml') return 'SVG image';
  return m || 'File';
}

function validateFile(file) {
  if (!ACCEPTED_TYPES.includes(file.type)) {
    return 'Unsupported file type. Use PNG, JPEG, GIF, or WebP.';
  }
  if (file.size <= 0) return 'File is empty.';
  if (file.size > MAX_UPLOAD_BYTES) return 'File is larger than 8 MB.';
  return null;
}

async function copyText(text) {
  try {
    if (navigator.clipboard && navigator.clipboard.writeText) {
      await navigator.clipboard.writeText(text);
      return true;
    }
  } catch (_) {
    // Fall through to the legacy path.
  }
  const area = document.createElement('textarea');
  area.value = text;
  area.style.position = 'fixed';
  area.style.opacity = '0';
  document.body.appendChild(area);
  area.select();
  const ok = document.execCommand && document.execCommand('copy');
  area.remove();
  return !!ok;
}

/**
 * WordPress-like Media Library screen.
 * Uses the store-backed /api/media endpoints (uploaded + built-in media).
 */
export async function renderMediaScreen(container, ctx) {
  container.innerHTML = `
    <div class="vibe-card vibe-media">
      <div class="vibe-toolbar">
        <div class="vibe-media-actions">
          <button type="button" class="vibe-btn primary" data-add>Add New Media File</button>
          <span class="muted" data-count></span>
        </div>
        <div class="vibe-toolbar-actions">
          <input class="vibe-input" data-search placeholder="Search media..." />
          <select class="vibe-input vibe-media-select" data-filter aria-label="Filter media">
            <option value="all">All media</option>
            <option value="upload">Uploaded</option>
            <option value="builtin">Built-in</option>
          </select>
          <select class="vibe-input vibe-media-select" data-sort aria-label="Sort media">
            <option value="date">Newest</option>
            <option value="name">Name</option>
            <option value="size">Largest</option>
          </select>
          <button type="button" class="vibe-btn" data-view>List view</button>
          <button type="button" class="vibe-btn" data-refresh>Refresh</button>
        </div>
      </div>
      <div class="vibe-media-bulk" data-bulk hidden>
        <label class="vibe-media-bulk-all"><input type="checkbox" data-select-all /> Select all uploaded</label>
        <span class="muted" data-bulk-count>0 selected</span>
        <div class="vibe-toolbar-actions">
          <button type="button" class="vibe-btn" data-clear>Clear</button>
          <button type="button" class="vibe-btn danger" data-bulk-delete>Delete permanently</button>
        </div>
      </div>
      <div data-list><p class="muted">Loading...</p></div>
    </div>
    <input type="file" data-file-input accept="${UPLOAD_ACCEPT}" multiple hidden />
    <div class="vibe-modal-backdrop" data-modal hidden></div>
    <div class="vibe-modal-backdrop" data-upload-modal hidden></div>
    <div class="vibe-drop-overlay" data-drop-overlay hidden><div>Drop files to upload</div></div>
  `;

  const listHost = container.querySelector('[data-list]');
  const countHost = container.querySelector('[data-count]');
  const searchInput = container.querySelector('[data-search]');
  const filterSelect = container.querySelector('[data-filter]');
  const sortSelect = container.querySelector('[data-sort]');
  const viewBtn = container.querySelector('[data-view]');
  const bulkBar = container.querySelector('[data-bulk]');
  const bulkCount = container.querySelector('[data-bulk-count]');
  const selectAllBox = container.querySelector('[data-select-all]');
  const bulkDeleteBtn = container.querySelector('[data-bulk-delete]');
  const clearBtn = container.querySelector('[data-clear]');
  const fileInput = container.querySelector('[data-file-input]');
  const modal = container.querySelector('[data-modal]');
  const uploadModal = container.querySelector('[data-upload-modal]');
  const dropOverlay = container.querySelector('[data-drop-overlay]');

  let items = [];
  let view = 'grid';
  let selected = new Set();
  let activeItem = null;
  let searchTimer = null;
  let disposed = false;

  const closeModals = () => {
    modal.hidden = true;
    modal.innerHTML = '';
    activeItem = null;
  };

  const onKeyDown = (event) => {
    if (event.key !== 'Escape') return;
    if (!modal.hidden) closeModals();
    if (!uploadModal.hidden) uploadModal.hidden = true;
  };
  document.addEventListener('keydown', onKeyDown);

  const requestList = async () => {
    const params = new URLSearchParams();
    const source = filterSelect.value;
    const sort = sortSelect.value;
    const q = searchInput.value.trim();
    if (source !== 'all') params.set('source', source);
    if (q) params.set('q', q);
    if (sort && sort !== 'date') params.set('sort', sort);
    const suffix = params.toString() ? '?' + params.toString() : '';
    const data = await ctx.api.get('/api/media' + suffix);
    return Array.isArray(data) ? data : Array.isArray(data && data.items) ? data.items : [];
  };

  const uploadableItems = () => items.filter((item) => item.source === 'upload');
  const visibleUploadIds = () => uploadableItems().map((item) => item.id);

  const updateBulkBar = () => {
    const uploads = visibleUploadIds();
    bulkBar.hidden = uploads.length === 0;
    for (const id of [...selected]) {
      if (!uploads.includes(id)) selected.delete(id);
    }
    bulkCount.textContent = selected.size + ' selected';
    bulkDeleteBtn.disabled = selected.size === 0;
    selectAllBox.checked = uploads.length > 0 && selected.size === uploads.length;
    selectAllBox.indeterminate = selected.size > 0 && selected.size < uploads.length;
  };

  const renderGrid = () => {
    if (!items.length) {
      const hasFilter = !!searchInput.value.trim() || filterSelect.value !== 'all';
      listHost.innerHTML = `<div class="vibe-slot-empty">${
        hasFilter ? 'No media matches your search.' : 'No media files yet. Click "Add New Media File" to upload.'
      }</div>`;
      return;
    }
    const cards = items
      .map((item) => {
        const isUpload = item.source === 'upload';
        const checked = selected.has(item.id);
        const dims = item.width && item.height ? `${item.width} × ${item.height}` : '';
        return (
          `<div class="vibe-media-item${checked ? ' selected' : ''}" data-item="${escapeHtml(item.id)}">` +
          `<div class="vibe-media-thumb">` +
          `<img src="${escapeHtml(item.url || '')}" alt="${escapeHtml(item.alt || item.name || '')}" loading="lazy" />` +
          (isUpload
            ? `<label class="vibe-media-check" title="Select"><input type="checkbox" data-select="${escapeHtml(
                item.id
              )}" ${checked ? 'checked' : ''} /></label>`
            : '') +
          `<span class="vibe-media-source">${item.source === 'builtin' ? 'Built-in' : 'Uploaded'}</span>` +
          `</div>` +
          `<div class="vibe-media-meta">` +
          `<strong title="${escapeHtml(item.name || '')}">${escapeHtml(item.name || '')}</strong>` +
          `<span class="muted">${escapeHtml(typeLabel(item.mime))} · ${escapeHtml(formatBytes(item.size))}${
            dims ? ' · ' + escapeHtml(dims) : ''
          }</span>` +
          `</div>` +
          `</div>`
        );
      })
      .join('');
    listHost.innerHTML = `<div class="vibe-media-grid">${cards}</div>`;
  };

  const renderList = () => {
    if (!items.length) {
      const hasFilter = !!searchInput.value.trim() || filterSelect.value !== 'all';
      listHost.innerHTML = `<div class="vibe-slot-empty">${
        hasFilter ? 'No media matches your search.' : 'No media files yet. Click "Add New Media File" to upload.'
      }</div>`;
      return;
    }
    const rows = items
      .map((item) => {
        const isUpload = item.source === 'upload';
        const checked = selected.has(item.id);
        const dims = item.width && item.height ? `${item.width} × ${item.height}` : '—';
        return (
          `<tr class="vibe-media-row${checked ? ' selected' : ''}" data-item="${escapeHtml(item.id)}">` +
          `<td>${isUpload ? `<input type="checkbox" data-select="${escapeHtml(item.id)}" ${checked ? 'checked' : ''} />` : ''}</td>` +
          `<td><img class="vibe-media-list-thumb" src="${escapeHtml(item.url || '')}" alt="" loading="lazy" /></td>` +
          `<td><strong>${escapeHtml(item.name || '')}</strong></td>` +
          `<td>${escapeHtml(typeLabel(item.mime))}</td>` +
          `<td>${escapeHtml(formatBytes(item.size))}</td>` +
          `<td>${escapeHtml(dims)}</td>` +
          `<td>${escapeHtml(formatDate(item.createdAt || item.created_at))}</td>` +
          `<td>${item.source === 'builtin' ? 'Built-in' : 'Uploaded'}</td>` +
          `</tr>`
        );
      })
      .join('');
    listHost.innerHTML =
      `<div class="vibe-table-meta muted">${items.length} media file(s)</div>` +
      `<div class="vibe-table-wrap"><table class="vibe-table"><thead><tr>` +
      `<th></th><th></th><th>File</th><th>Type</th><th>Size</th><th>Dimensions</th><th>Date</th><th>Source</th>` +
      `</tr></thead><tbody>${rows}</tbody></table></div>`;
  };

  const draw = () => {
    countHost.textContent = items.length + ' item(s)';
    viewBtn.textContent = view === 'grid' ? 'List view' : 'Grid view';
    if (view === 'grid') renderGrid();
    else renderList();
    updateBulkBar();
  };

  const load = async () => {
    try {
      if (!items.length) listHost.innerHTML = '<p class="muted">Loading...</p>';
      items = await requestList();
      if (disposed) return;
      draw();
    } catch (error) {
      listHost.innerHTML = `<p class="vibe-error">${escapeHtml(error.message)}</p>`;
    }
  };

  const openDetails = (item) => {
    activeItem = item;
    const isUpload = item.source === 'upload';
    const url = location.origin + (item.url || '');
    modal.innerHTML = `
      <div class="vibe-modal vibe-media-modal" role="dialog" aria-modal="true" aria-label="Attachment details">
        <header class="vibe-modal-head">
          <strong>Attachment details</strong>
          <button type="button" class="vibe-icon-btn" data-modal-close aria-label="Close">×</button>
        </header>
        <div class="vibe-media-details">
          <div class="vibe-media-preview">
            <img src="${escapeHtml(item.url || '')}" alt="${escapeHtml(item.alt || item.name || '')}" />
          </div>
          <div class="vibe-media-fields">
            <div class="vibe-field">
              <label for="media-detail-title">Title</label>
              <input id="media-detail-title" type="text" data-edit-name value="${escapeHtml(item.name || '')}" ${
                isUpload ? '' : 'readonly'
              } />
            </div>
            <div class="vibe-field">
              <label for="media-detail-alt">Alt text</label>
              <input id="media-detail-alt" type="text" data-edit-alt value="${escapeHtml(item.alt || '')}" ${
                isUpload ? '' : 'readonly'
              } />
            </div>
            <div class="vibe-field">
              <label for="media-detail-url">File URL</label>
              <div class="vibe-media-url-row">
                <input id="media-detail-url" type="text" data-edit-url value="${escapeHtml(url)}" readonly />
                <button type="button" class="vibe-btn" data-copy-url>Copy URL</button>
              </div>
            </div>
            <dl class="vibe-media-facts">
              <dt>File type</dt><dd>${escapeHtml(typeLabel(item.mime))}</dd>
              <dt>File size</dt><dd>${escapeHtml(formatBytes(item.size))}</dd>
              ${
                item.width && item.height
                  ? `<dt>Dimensions</dt><dd>${escapeHtml(item.width)} × ${escapeHtml(item.height)} px</dd>`
                  : ''
              }
              <dt>Uploaded on</dt><dd>${escapeHtml(formatDate(item.createdAt || item.created_at))}</dd>
              <dt>Source</dt><dd>${isUpload ? 'Uploaded' : 'Built-in (read-only)'}</dd>
            </dl>
            <div class="vibe-media-detail-actions">
              ${
                isUpload
                  ? `<button type="button" class="vibe-btn primary" data-save-detail>Save changes</button>` +
                    `<button type="button" class="vibe-btn danger" data-delete-detail>Delete permanently</button>`
                  : ''
              }
              <button type="button" class="vibe-btn" data-modal-close>Close</button>
            </div>
          </div>
        </div>
      </div>
    `;
    modal.hidden = false;
    modal.querySelectorAll('[data-modal-close]').forEach((btn) => btn.addEventListener('click', closeModals));
    modal.querySelector('[data-copy-url]').addEventListener('click', async () => {
      const ok = await copyText(url);
      ctx.app.notify(ok ? 'URL copied to clipboard' : 'Could not copy URL', ok ? 'success' : 'error');
    });
    if (!isUpload) return;

    const saveBtn = modal.querySelector('[data-save-detail]');
    saveBtn.addEventListener('click', async () => {
      const name = modal.querySelector('[data-edit-name]').value.trim();
      const alt = modal.querySelector('[data-edit-alt]').value.trim();
      if (!name) {
        ctx.app.notify('Title cannot be empty', 'error');
        return;
      }
      saveBtn.disabled = true;
      saveBtn.textContent = 'Saving...';
      try {
        const updated = await ctx.api.put('/api/media/' + encodeURIComponent(item.id), { name, alt });
        const index = items.findIndex((x) => x.id === item.id);
        if (index !== -1) items[index] = { ...items[index], ...(updated || { name, alt }) };
        draw();
        openDetails(items.find((x) => x.id === item.id) || { ...item, name, alt });
        ctx.app.notify('Media details saved', 'success');
      } catch (error) {
        saveBtn.disabled = false;
        saveBtn.textContent = 'Save changes';
        ctx.app.notify(error.message, 'error');
      }
    });

    modal.querySelector('[data-delete-detail]').addEventListener('click', async () => {
      if (!window.confirm('Permanently delete "' + (item.name || 'this file') + '"?')) return;
      try {
        await ctx.api.del('/api/media/' + encodeURIComponent(item.id));
        selected.delete(item.id);
        closeModals();
        ctx.app.notify('Media file deleted', 'success');
        await load();
      } catch (error) {
        ctx.app.notify(error.message, 'error');
      }
    });
  };

  // ---------- Upload flow ----------

  const uploadFile = async (entry) => {
    entry.status = 'uploading';
    entry.message = 'Uploading...';
    drawUploadQueue();
    const dataUrl = await readAsDataUrl(entry.file);
    const size = entry.file.type.startsWith('image/') ? await readImageSize(entry.file) : null;
    const alt = entry.file.name.replace(/\.[^.]+$/, '').replace(/[-_]+/g, ' ').trim();
    const payload = {
      filename: entry.file.name,
      dataUrl,
      alt,
    };
    if (size && size.width && size.height) {
      payload.width = size.width;
      payload.height = size.height;
    }
    const created = await ctx.api.post('/api/media', payload);
    entry.status = 'done';
    entry.message = 'Uploaded';
    entry.result = created;
  };

  const drawUploadQueue = () => {
    const queueHost = uploadModal.querySelector('[data-queue]');
    const uploadBtn = uploadModal.querySelector('[data-start-upload]');
    if (!queueHost) return;
    if (!uploadEntries.length) {
      queueHost.innerHTML = '<p class="muted">No files selected yet.</p>';
    } else {
      queueHost.innerHTML = uploadEntries
        .map(
          (entry, index) =>
            `<div class="vibe-upload-row" data-upload-row="${index}">` +
            `<div class="vibe-upload-info"><strong>${escapeHtml(entry.file.name)}</strong>` +
            `<span class="muted">${escapeHtml(formatBytes(entry.file.size))} · ${escapeHtml(
              entry.label
            )}</span></div>` +
            `<span class="vibe-status ${
              entry.status === 'done' ? 'ok' : entry.status === 'error' ? 'error' : entry.status === 'pending' ? 'warn' : 'info'
            }">${escapeHtml(entry.label)}</span>` +
            (entry.status === 'error' && entry.message !== entry.label
              ? `<span class="vibe-error">${escapeHtml(entry.message)}</span>`
              : '') +
            `</div>`
        )
        .join('');
    }
    const pending = uploadEntries.some((entry) => entry.status === 'pending' || entry.status === 'uploading');
    if (uploadBtn) {
      uploadBtn.disabled = pending || !uploadEntries.some((entry) => entry.status === 'pending');
      uploadBtn.textContent = uploading ? 'Uploading...' : 'Upload';
    }
  };

  let uploadEntries = [];
  let uploading = false;
  let uploadDoneCount = 0;

  const addFiles = (fileList) => {
    const files = Array.from(fileList || []);
    if (!files.length) return;
    const entries = files.map((file) => {
      const problem = validateFile(file);
      return {
        file,
        status: problem ? 'error' : 'pending',
        label: problem ? 'Invalid file' : 'Queued',
        message: problem || '',
      };
    });
    uploadEntries = uploadEntries.concat(entries);
    openUploadModal();
    drawUploadQueue();
  };

  const openUploadModal = () => {
    if (uploadModal.hidden) {
      uploadEntries = [];
      uploadDoneCount = 0;
      uploadModal.innerHTML = `
        <div class="vibe-modal vibe-upload-modal" role="dialog" aria-modal="true" aria-label="Upload media">
          <header class="vibe-modal-head">
            <strong>Upload media</strong>
            <button type="button" class="vibe-icon-btn" data-upload-close aria-label="Close">×</button>
          </header>
          <div class="vibe-modal-body">
            <div class="vibe-dropzone" data-dropzone>
              <strong>Drop files to upload</strong>
              <span class="muted">or</span>
              <button type="button" class="vibe-btn primary" data-pick-files>Select files</button>
              <span class="muted">PNG, JPEG, GIF, or WebP · max 8 MB each</span>
            </div>
            <div class="vibe-upload-queue" data-queue></div>
          </div>
          <footer class="vibe-modal-foot">
            <button type="button" class="vibe-btn" data-upload-close>Close</button>
            <button type="button" class="vibe-btn primary" data-start-upload>Upload</button>
          </footer>
        </div>
      `;
      uploadModal.hidden = false;
      uploadModal.querySelectorAll('[data-upload-close]').forEach((btn) =>
        btn.addEventListener('click', () => {
          uploadModal.hidden = true;
          uploadEntries = [];
        })
      );
      uploadModal.querySelector('[data-pick-files]').addEventListener('click', () => fileInput.click());
      const dropzone = uploadModal.querySelector('[data-dropzone]');
      dropzone.addEventListener('click', (event) => {
        if (event.target.closest('[data-pick-files]')) return;
        fileInput.click();
      });
      dropzone.addEventListener('dragover', (event) => {
        event.preventDefault();
        dropzone.classList.add('dragging');
      });
      dropzone.addEventListener('dragleave', () => dropzone.classList.remove('dragging'));
      dropzone.addEventListener('drop', (event) => {
        event.preventDefault();
        dropzone.classList.remove('dragging');
        addFiles(event.dataTransfer ? event.dataTransfer.files : null);
      });
      uploadModal.querySelector('[data-start-upload]').addEventListener('click', startUpload);
    }
    drawUploadQueue();
  };

  const startUpload = async () => {
    if (uploading) return;
    const pending = uploadEntries.filter((entry) => entry.status === 'pending');
    if (!pending.length) return;
    uploading = true;
    drawUploadQueue();
    let failed = 0;
    for (const entry of pending) {
      try {
        await uploadFile(entry);
        entry.label = 'Uploaded';
      } catch (error) {
        entry.status = 'error';
        entry.label = 'Failed';
        entry.message = error.message;
        failed += 1;
      }
      drawUploadQueue();
    }
    uploading = false;
    drawUploadQueue();
    await load();
    if (failed) ctx.app.notify(failed + ' file(s) failed to upload', 'error');
    else ctx.app.notify('Upload complete', 'success');
  };

  fileInput.addEventListener('change', () => {
    const files = fileInput.files;
    addFiles(files);
    // Auto-start when the user picks files from the upload modal.
    if (!uploading && uploadEntries.some((entry) => entry.status === 'pending')) startUpload();
    fileInput.value = '';
  });

  // Clicking "Add New Media File" opens the upload modal first.
  container.querySelector('[data-add]').addEventListener('click', openUploadModal);

  // ---------- Drag & drop onto the screen ----------
  let dragDepth = 0;
  const hasFiles = (event) => event.dataTransfer && Array.from(event.dataTransfer.types || []).includes('Files');
  const onDragEnter = (event) => {
    if (!hasFiles(event)) return;
    event.preventDefault();
    dragDepth += 1;
    dropOverlay.hidden = false;
  };
  const onDragOver = (event) => {
    if (!hasFiles(event)) return;
    event.preventDefault();
  };
  const onDragLeave = (event) => {
    if (!hasFiles(event)) return;
    dragDepth = Math.max(0, dragDepth - 1);
    if (dragDepth === 0) dropOverlay.hidden = true;
  };
  const onDrop = (event) => {
    if (!hasFiles(event)) return;
    event.preventDefault();
    dragDepth = 0;
    dropOverlay.hidden = true;
    addFiles(event.dataTransfer.files);
    if (!uploading && uploadEntries.some((entry) => entry.status === 'pending')) startUpload();
  };
  container.addEventListener('dragenter', onDragEnter);
  container.addEventListener('dragover', onDragOver);
  container.addEventListener('dragleave', onDragLeave);
  container.addEventListener('drop', onDrop);

  // ---------- Toolbar / list interactions ----------
  searchInput.addEventListener('input', () => {
    clearTimeout(searchTimer);
    searchTimer = setTimeout(load, 250);
  });
  filterSelect.addEventListener('change', load);
  sortSelect.addEventListener('change', load);
  container.querySelector('[data-refresh]').addEventListener('click', load);
  viewBtn.addEventListener('click', () => {
    view = view === 'grid' ? 'list' : 'grid';
    draw();
  });

  listHost.addEventListener('click', (event) => {
    const checkbox = event.target.closest('[data-select]');
    if (checkbox) return;
    const row = event.target.closest('[data-item]');
    if (!row) return;
    const item = items.find((x) => x.id === row.getAttribute('data-item'));
    if (item) openDetails(item);
  });
  listHost.addEventListener('change', (event) => {
    const box = event.target.closest('[data-select]');
    if (!box) return;
    const id = box.getAttribute('data-select');
    if (box.checked) selected.add(id);
    else selected.delete(id);
    box.closest('[data-item]')?.classList.toggle('selected', box.checked);
    box.closest('tr')?.classList.toggle('selected', box.checked);
    updateBulkBar();
  });

  selectAllBox.addEventListener('change', () => {
    const uploads = visibleUploadIds();
    if (selectAllBox.checked) selected = new Set(uploads);
    else selected = new Set();
    draw();
  });
  clearBtn.addEventListener('click', () => {
    selected = new Set();
    draw();
  });
  bulkDeleteBtn.addEventListener('click', async () => {
    const ids = [...selected];
    if (!ids.length) return;
    if (!window.confirm('Permanently delete ' + ids.length + ' media file(s)? This cannot be undone.')) return;
    bulkDeleteBtn.disabled = true;
    let failed = 0;
    for (const id of ids) {
      try {
        await ctx.api.del('/api/media/' + encodeURIComponent(id));
        selected.delete(id);
      } catch (_) {
        failed += 1;
      }
    }
    bulkDeleteBtn.disabled = false;
    ctx.app.notify(failed ? failed + ' file(s) could not be deleted' : 'Selected media deleted', failed ? 'error' : 'success');
    await load();
  });

  modal.addEventListener('click', (event) => {
    if (event.target === modal) closeModals();
  });
  uploadModal.addEventListener('click', (event) => {
    if (event.target === uploadModal) {
      uploadModal.hidden = true;
      uploadEntries = [];
    }
  });

  await load();

  return () => {
    disposed = true;
    clearTimeout(searchTimer);
    document.removeEventListener('keydown', onKeyDown);
    container.removeEventListener('dragenter', onDragEnter);
    container.removeEventListener('dragover', onDragOver);
    container.removeEventListener('dragleave', onDragLeave);
    container.removeEventListener('drop', onDrop);
  };
}
