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

local function render_element(el)
  if not el then return "" end
  local tag = escape_html(el.tag or "div")
  local class_attr = ""
  if el.classes and #el.classes > 0 then
    class_attr = string.format(' class="%s"', escape_html(table.concat(el.classes, " ")))
  end
  local style_attr = ""
  if el.inline_style and el.inline_style ~= "" then
    style_attr = string.format(' style="%s"', escape_html(el.inline_style))
  end
  local id_attr = ""
  if el.id and el.id ~= "" then
    id_attr = string.format(' data-id="%s"', escape_html(el.id))
  end

  if tag == "img" then
    local src = (el.settings and el.settings.url) or ""
    local alt = (el.settings and el.settings.alt) or ""
    return string.format('<img%s%s%s src="%s" alt="%s" />', id_attr, class_attr, style_attr, escape_html(src), escape_html(alt))
  end

  local inner = escape_html(el.content or "")
  if el.children and #el.children > 0 then
    local buf = {}
    for _, child in ipairs(el.children) do
      table.insert(buf, render_element(child))
    end
    inner = inner .. table.concat(buf, "\n")
  end

  return string.format("<%s%s%s%s>%s</%s>", tag, id_attr, class_attr, style_attr, inner, tag)
end

function M.render(template, ctx)
  ctx = ctx or {}
  local title = ctx.title or "Embroidery Storefront"
  local doc_root = ctx.document_root or "public"
  local elements = ctx.elements or {}

  -- If Luma is installed and a .luma template exists, use Luma
  if ok and luma and luma.render_file then
    local tpl_path = string.format("%s/templates/%s.luma", THEME_DIR, template)
    local f = io.open(tpl_path, "r")
    if f then
      f:close()
      return luma.render_file(tpl_path, ctx)
    end
  end

  local rendered_elements = {}
  for _, el in ipairs(elements) do
    table.insert(rendered_elements, render_element(el))
  end
  local body_html = table.concat(rendered_elements, "\n")
  if body_html == "" then
    body_html = '<div id="island-page-content" data-island="page-content" data-api="/api/pages/home">Loading island...</div>'
  end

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
    <nav><a href="/editor">Open Live Editor</a> | <a href="/dashboard">Vibe Dashboard</a></nav>
  </header>
  <main>
    %s
  </main>
  <footer>
    <small>SSR by mlua (%s) | document_root: %s</small>
  </footer>
</body>
</html>]], escape_html(title), escape_html(title), body_html, escape_html(ACTIVE_THEME), escape_html(doc_root))
end

return M
