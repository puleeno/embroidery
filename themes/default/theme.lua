local M = {}

local ok, luma = pcall(require, "luma")

local function escape_html(str)
  if str == nil then return "" end
  return tostring(str)
    :gsub("&", "&amp;")
    :gsub("<", "&lt;")
    :gsub(">", "&gt;")
    :gsub('"', "&quot;")
end

local function attrs(el)
  local classes = el.classes or {}
  local cls = #classes > 0 and string.format(' class="%s"', escape_html(table.concat(classes, " "))) or ""
  local sty = (el.inline_style and el.inline_style ~= "") and string.format(' style="%s"', escape_html(el.inline_style)) or ""
  local id = (el.id and el.id ~= "") and string.format(' data-id="%s"', escape_html(el.id)) or ""
  return id .. cls .. sty
end

-- Strategy Registry for Elementor widgets
local WIDGET_RENDERERS = {}

function M.register_widget(name, renderer_fn)
  WIDGET_RENDERERS[name] = renderer_fn
end

M.register_widget("heading", function(el, a)
  local tag = escape_html(el.tag or "h2")
  return string.format("<%s%s>%s</%s>", tag, a, escape_html(el.content), tag)
end)

M.register_widget("text-editor", function(el, a)
  return string.format("<div%s>%s</div>", a, el.content or "")
end)

M.register_widget("image", function(el, a, s)
  local src = (type(s.image) == "table" and s.image.url) or s.url or ""
  return string.format('<img%s src="%s" alt="%s" />', a, escape_html(src), escape_html(s.alt or ""))
end)

M.register_widget("video", function(_, a, s)
  local url = s.youtube_url or s.vimeo_url or s.hosted_url or ""
  return string.format('<div%s><iframe src="%s" frameborder="0" allowfullscreen></iframe></div>', a, escape_html(url))
end)

M.register_widget("button", function(el, a, s)
  local href = (type(s.link) == "table" and s.link.url) or s.url or "#"
  return string.format('<a%s href="%s">%s</a>', a, escape_html(href), escape_html(el.content))
end)

M.register_widget("divider", function(_, a) return string.format("<hr%s />", a) end)

M.register_widget("spacer", function(_, a, s)
  local h = (type(s.space) == "table" and s.space.size) or s.space or 40
  return string.format('<div%s style="height:%spx"></div>', a, escape_html(h))
end)

M.register_widget("google_maps", function(_, a, s)
  return string.format('<div%s><iframe src="https://maps.google.com/maps?q=%s&output=embed" frameborder="0"></iframe></div>', a, escape_html(s.address or "London"))
end)

M.register_widget("icon", function(_, a, s)
  local icon = (type(s.selected_icon) == "table" and s.selected_icon.value) or s.icon or "fa fa-star"
  return string.format('<div%s><i class="%s"></i></div>', a, escape_html(icon))
end)

M.register_widget("icon-box", function(_, a, s)
  local icon = (type(s.selected_icon) == "table" and s.selected_icon.value) or s.icon or "fa fa-star"
  return string.format('<div%s><i class="%s"></i><h3>%s</h3><p>%s</p></div>', a, escape_html(icon), escape_html(s.title_text or ""), escape_html(s.description_text or ""))
end)

M.register_widget("image-box", function(_, a, s)
  local src = (type(s.image) == "table" and s.image.url) or ""
  return string.format('<div%s><img src="%s" alt="" /><h3>%s</h3><p>%s</p></div>', a, escape_html(src), escape_html(s.title_text or ""), escape_html(s.description_text or ""))
end)

local function render_gallery(_, a, s)
  local imgs = {}
  for _, img in ipairs(s.gallery or s.carousel or {}) do
    local u = type(img) == "table" and img.url or img
    table.insert(imgs, string.format('<img src="%s" alt="" />', escape_html(u)))
  end
  return string.format("<div%s>%s</div>", a, table.concat(imgs, ""))
end
M.register_widget("image-gallery", render_gallery)
M.register_widget("image-carousel", render_gallery)

M.register_widget("banner-slider", function(_, a)
  return string.format('<div%s data-island="banner-slider"></div>', a)
end)

M.register_widget("icon-list", function(_, a, s)
  local items = {}
  for _, it in ipairs(s.icon_list or {}) do
    table.insert(items, string.format("<li>%s</li>", escape_html(it.text or "")))
  end
  return string.format("<ul%s>%s</ul>", a, table.concat(items, ""))
end)

M.register_widget("counter", function(_, a, s)
  return string.format("<div%s><span>%s</span><strong>%s</strong><span>%s</span><div>%s</div></div>", a, escape_html(s.prefix or ""), escape_html(s.ending_number or "100"), escape_html(s.suffix or ""), escape_html(s.title or ""))
end)

M.register_widget("progress", function(_, a, s)
  local pct = (type(s.percent) == "table" and s.percent.size) or s.percent or 50
  return string.format('<div%s><div>%s</div><progress value="%s" max="100"></progress></div>', a, escape_html(s.title or ""), escape_html(pct))
end)

M.register_widget("testimonial", function(_, a, s)
  return string.format("<blockquote%s><p>%s</p><footer>%s — %s</footer></blockquote>", a, escape_html(s.testimonial_content or ""), escape_html(s.testimonial_name or ""), escape_html(s.testimonial_job or ""))
end)

local function render_accordion(_, a, s)
  local items = {}
  for _, it in ipairs(s.tabs or {}) do
    table.insert(items, string.format("<details><summary>%s</summary><div>%s</div></details>", escape_html(it.tab_title or ""), it.tab_content or ""))
  end
  return string.format("<div%s>%s</div>", a, table.concat(items, ""))
end
M.register_widget("tabs", render_accordion)
M.register_widget("accordion", render_accordion)
M.register_widget("toggle", render_accordion)

M.register_widget("social-icons", function(_, a, s)
  local icons = {}
  for _, it in ipairs(s.social_icon_list or {}) do
    local u = (type(it.link) == "table" and it.link.url) or "#"
    table.insert(icons, string.format('<a href="%s">%s</a>', escape_html(u), escape_html(it.social or "social")))
  end
  return string.format("<div%s>%s</div>", a, table.concat(icons, " "))
end)

M.register_widget("alert", function(_, a, s)
  return string.format('<div%s role="alert"><strong>%s</strong><p>%s</p></div>', a, escape_html(s.alert_title or "Alert"), escape_html(s.alert_description or ""))
end)

M.register_widget("audio", function(_, a, s)
  local src = (type(s.link) == "table" and s.link.url) or s.url or ""
  return string.format('<audio%s controls src="%s"></audio>', a, escape_html(src))
end)

M.register_widget("html", function(_, a, s) return string.format("<div%s>%s</div>", a, s.html or "") end)
M.register_widget("menu-anchor", function(_, a, s) return string.format('<div%s id="%s"></div>', a, escape_html(s.anchor or "")) end)
M.register_widget("shortcode", function(_, a, s) return string.format("<div%s>%s</div>", a, escape_html(s.shortcode or "")) end)

local function render_element(el)
  if not el then return "" end
  if el.el_type == "widget" then
    local renderer = WIDGET_RENDERERS[el.widget_type or ""]
    local a = attrs(el)
    if renderer then
      return renderer(el, a, el.settings or {})
    end
    return string.format("<div%s>%s</div>", a, escape_html(el.content or ""))
  end

  local tag = escape_html(el.tag or "div")
  local buf = {}
  for _, child in ipairs(el.children or {}) do
    table.insert(buf, render_element(child))
  end
  return string.format("<%s%s>%s</%s>", tag, attrs(el), table.concat(buf, "\n"), tag)
end

function M.render(template, ctx)
  ctx = ctx or {}
  local title = ctx.title or "Embroidery Storefront"
  local doc_root = ctx.document_root or "public"
  local elements = ctx.elements or {}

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
