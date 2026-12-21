local M = {}

-- Try loading Luma template engine if available in package.path
local ok, luma = pcall(require, "luma")

local function escape_html(str)
  if str == nil then return "" end
  return tostring(str)
    :gsub("&", "&amp;")
    :gsub("<", "&lt;")
    :gsub(">", "&gt;")
    :gsub('"', "&quot;")
end

function M.render(template, ctx)
  ctx = ctx or {}
  local title = ctx.title or "Embroidery Storefront"
  local doc_root = ctx.document_root or "public"

  -- If Luma is installed and a .luma template exists, use Luma
  if ok and luma and luma.render_file then
    local tpl_path = string.format("%s/templates/%s.luma", THEME_DIR, template)
    local f = io.open(tpl_path, "r")
    if f then
      f:close()
      return luma.render_file(tpl_path, ctx)
    end
  end

  -- Default SSR output with an Island mount point hydrated by Rust JSON
  return string.format([[<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="UTF-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1.0" />
  <title>%s</title>
</head>
<body>
  <header>
    <h1>%s</h1>
    <nav><a href="/editor">Open Live Editor</a></nav>
  </header>
  <main>
    <div id="island-page-content" data-island="page-content" data-api="/api/pages/home">
      Loading island...
    </div>
  </main>
  <footer>
    <small>SSR by mlua (%s) | document_root: %s</small>
  </footer>
</body>
</html>]], escape_html(title), escape_html(title), escape_html(ACTIVE_THEME), escape_html(doc_root))
end

return M
