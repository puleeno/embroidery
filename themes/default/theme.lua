local M = {}

local ok, luma = pcall(require, "luma")

local function escape_html(str)
  if str == nil then return "" end
  return tostring(str)
    :gsub("&", "&amp;")
    :gsub("<", "&lt;")
    :gsub(">", "&gt;")
    :gsub('"', "&quot;")
    :gsub("'", "&#39;")
end

local function safe_url(url)
  local s = tostring(url or ""):gsub("^%s+", ""):gsub("%s+$", "")
  if s == "" then return "#" end
  if s:match("^/") or s:match("^#") or s:match("^https://") or s:match("^http://") then
    return s
  end
  return "#"
end

local function to_num(v, default)
  local n = tonumber(v)
  if n == nil then return default end
  return n
end

local function get_children(el)
  return el.children or el.elements or {}
end

local function get_el_type(el)
  return el.elType or el.el_type or el.type or "widget"
end

local function get_widget_type(el)
  return el.widgetType or el.widget_type or ""
end

local function get_settings(el)
  return el.settings or {}
end

local function classes_str(el)
  local classes = el.classes or {}
  if #classes > 0 then
    return table.concat(classes, " ")
  end
  local t = get_el_type(el)
  local wt = get_widget_type(el)
  local out = { "emb-" .. t }
  if wt ~= "" then table.insert(out, "emb-widget-" .. wt) end
  return table.concat(out, " ")
end

local function style_attr(style)
  if style and style ~= "" then
    return string.format(' style="%s"', escape_html(style))
  end
  return ""
end

local function id_attr(el)
  if el.id and el.id ~= "" then
    return string.format(' data-id="%s"', escape_html(el.id))
  end
  return ""
end

local function vis_class(s)
  local parts = {}
  if s.hide_desktop then table.insert(parts, "emb-hide-desktop") end
  if s.hide_tablet then table.insert(parts, "emb-hide-tablet") end
  if s.hide_mobile then table.insert(parts, "emb-hide-mobile") end
  return table.concat(parts, " ")
end

local function merge_classes(a, b)
  if a == "" then return b end
  if b == "" then return a end
  return a .. " " .. b
end

local function normalize_video_embed(url)
  local raw = tostring(url or "")
  local yt = raw:match("youtube%.com/watch%?v=([%w_%-]+)") or raw:match("youtu%.be/([%w_%-]+)")
  if yt then return "https://www.youtube.com/embed/" .. yt end
  local vimeo = raw:match("vimeo%.com/(%d+)")
  if vimeo then return "https://player.vimeo.com/video/" .. vimeo end
  if raw:match("^https://www%.youtube%.com/embed/") or raw:match("^https://player%.vimeo%.com/") then
    return raw
  end
  return raw ~= "" and raw or "https://www.youtube.com/embed/XHOmBV4js_E"
end

local function rich_text(s)
  if s == nil then return "" end
  local str = tostring(s)
  -- If it looks like plain text, escape and convert newlines.
  if not str:find("[<>]") then
    return (escape_html(str):gsub("\n", "<br>"))
  end
  -- For HTML content from trusted editor data, pass through as-is (matches editor/preview behavior).
  return str
end

local function render_widget(widget)
  local s = get_settings(widget)
  local wt = get_widget_type(widget)
  local anim = (s.animation and s.animation ~= "none") and ("animated " .. escape_html(s.animation)) or ""

  if wt == "heading" then
    local tag = s.header_size or widget.tag or "h2"
    local allowed = {h1=true,h2=true,h3=true,h4=true,h5=true,h6=true,p=true,div=true}
    if not allowed[tag] then tag = "h2" end
    local content = s.title or widget.content or "Heading"
    local style = string.format("text-align:%s;color:%s;font-family:'%s',sans-serif;font-size:%spx;font-weight:%s;margin:0 0 10px;line-height:1.25;",
      escape_html(s.align or "left"),
      escape_html(s.title_color or "#495157"),
      escape_html(s.font_family or "Roboto"),
      tostring(to_num(s.font_size, 28)),
      escape_html(tostring(s.font_weight or "600"))
    )
    return string.format('<%s class="%s" style="%s">%s</%s>', tag, anim, style, escape_html(content), tag)

  elseif wt == "text-editor" then
    local content = s.text or s.editor or widget.content or ""
    local style = string.format("text-align:%s;color:%s;font-size:%spx;line-height:%s;margin-bottom:10px;",
      escape_html(s.align or "left"),
      escape_html(s.text_color or "#6d7882"),
      tostring(to_num(s.font_size, 15)),
      tostring(s.line_height or 1.65)
    )
    return string.format('<div class="emb-richtext %s" style="%s">%s</div>', anim, style, rich_text(content))

  elseif wt == "image" then
    local url = (type(s.image) == "table" and s.image.url) or s.url or ""
    local alt = s.alt or ""
    local caption = s.caption
    local fig_style = string.format("text-align:%s;margin:0 0 10px;", escape_html(s.align or "center"))
    local img_style = string.format("max-width:100%%;width:%s%%;border-radius:%spx;", tostring(to_num(s.width, 100)), tostring(to_num(s.border_radius, 0)))
    local cap_html = ""
    if caption and caption ~= "" then
      cap_html = string.format('<figcaption style="font-size:12px;color:#818a91;margin-top:6px;">%s</figcaption>', escape_html(caption))
    end
    return string.format('<figure class="%s" style="%s"><img src="%s" alt="%s" style="%s" loading="lazy" />%s</figure>',
      anim, fig_style, escape_html(safe_url(url)), escape_html(alt), img_style, cap_html)

  elseif wt == "video" then
    local url = s.youtube_url or s.vimeo_url or s.hosted_url or s.url or ""
    local embed = normalize_video_embed(url)
    return string.format('<div style="position:relative;padding-bottom:56.25%%;height:0;overflow:hidden;border-radius:3px;background:#000;"><iframe src="%s" title="Video" style="position:absolute;top:0;left:0;width:100%%;height:100%%;border:0;" allowfullscreen loading="lazy"></iframe></div>', escape_html(embed))

  elseif wt == "button" then
    local pad_map = {sm="8px 16px", md="12px 24px", lg="16px 34px"}
    local pad = pad_map[s.size or "md"] or "12px 24px"
    local href = (type(s.link) == "table" and s.link.url) or s.link or s.url or "#"
    local style = string.format("display:inline-block;background:%s;color:%s;padding:%s;border-radius:%spx;text-decoration:none;font-weight:500;",
      escape_html(s.background_color or "#39b54a"),
      escape_html(s.text_color or "#ffffff"),
      pad,
      tostring(to_num(s.border_radius, 3))
    )
    return string.format('<div class="%s" style="text-align:%s;margin-bottom:10px;"><a href="%s" style="%s">%s</a></div>',
      anim, escape_html(s.align or "left"), escape_html(safe_url(href)), style, escape_html(s.text or widget.content or "Button"))

  elseif wt == "divider" then
    local weight = to_num(s.weight, 1)
    local width = to_num(s.width, 100)
    local gap = to_num(s.gap, 15)
    local style = s.style or "solid"
    local color = s.color or "#d5dadf"
    return string.format('<div style="padding:%spx 0;text-align:%s;"><span style="display:inline-block;width:%s%%;border-top:%spx %s %s;"></span></div>',
      tostring(gap), escape_html(s.align or "center"), tostring(width), tostring(weight), escape_html(style), escape_html(color))

  elseif wt == "spacer" then
    local space = (type(s.space) == "table" and s.space.size) or s.space or 40
    return string.format('<div style="height:%spx;"></div>', tostring(to_num(space, 40)))

  elseif wt == "google_maps" then
    local addr = s.address or "London Eye"
    local zoom = to_num(s.zoom, 12)
    local height = to_num(s.height, 240)
    return string.format('<iframe title="Map" loading="lazy" style="width:100%%;height:%spx;border:0;border-radius:3px;" src="https://maps.google.com/maps?q=%s&t=m&z=%s&output=embed&iwloc=near"></iframe>',
      tostring(height), escape_html(addr), tostring(zoom))

  elseif wt == "icon" then
    local icon = (type(s.selected_icon) == "table" and s.selected_icon.value) or s.icon or "fa fa-star"
    local size = to_num(s.size, 48)
    local color = s.primary_color or "#B7084E"
    return string.format('<div style="text-align:%s;font-size:%spx;color:%s;"><i class="%s"></i></div>',
      escape_html(s.align or "center"), tostring(size), escape_html(color), escape_html(icon))

  elseif wt == "icon-box" then
    local icon = (type(s.selected_icon) == "table" and s.selected_icon.value) or s.icon or "fa fa-bolt"
    return string.format('<div style="text-align:%s;padding:8px;"><div style="font-size:36px;color:%s;margin-bottom:12px;"><i class="%s"></i></div><h3 style="margin:0 0 8px;font-size:19px;color:%s;">%s</h3><p style="margin:0;font-size:14px;line-height:1.6;color:%s;">%s</p></div>',
      escape_html(s.align or "center"), escape_html(s.primary_color or "#B7084E"), escape_html(icon),
      escape_html(s.title_color or "#495157"), escape_html(s.title_text or ""),
      escape_html(s.text_color or "#6d7882"), escape_html(s.description_text or ""))

  elseif wt == "image-box" then
    local src = (type(s.image) == "table" and s.image.url) or s.image or ""
    return string.format('<div style="text-align:%s;"><img src="%s" alt="%s" style="max-width:100%%;border-radius:3px;margin-bottom:12px;" /><h3 style="margin:0 0 8px;font-size:19px;color:%s;">%s</h3><p style="margin:0;font-size:14px;line-height:1.6;color:%s;">%s</p></div>',
      escape_html(s.align or "center"), escape_html(safe_url(src)), escape_html(s.title_text or ""),
      escape_html(s.title_color or "#495157"), escape_html(s.title_text or ""),
      escape_html(s.text_color or "#6d7882"), escape_html(s.description_text or ""))

  elseif wt == "image-gallery" or wt == "image-carousel" then
    local items = s.gallery or s.carousel or {}
    local imgs = {}
    for _, img in ipairs(items) do
      local u = type(img) == "table" and img.url or img
      table.insert(imgs, string.format('<img src="%s" alt="" style="max-width:100%%;" loading="lazy" />', escape_html(safe_url(u))))
    end
    return string.format('<div class="emb-gallery">%s</div>', table.concat(imgs, ""))

  elseif wt == "icon-list" then
    local items = s.items or s.icon_list or {}
    local lis = {}
    for _, it in ipairs(items) do
      local icon = (type(it.icon) == "table" and it.icon.value) or it.icon or "fa fa-check"
      table.insert(lis, string.format('<li style="display:flex;align-items:center;gap:10px;margin-bottom:%spx;color:%s;font-size:15px;"><i class="%s" style="color:%s;"></i><span>%s</span></li>',
        tostring(to_num(s.space_between, 8)), escape_html(s.text_color or "#55595c"),
        escape_html(icon), escape_html(s.icon_color or "#39b54a"), escape_html(it.text or "")))
    end
    return string.format('<ul style="list-style:none;padding:0;margin:0;">%s</ul>', table.concat(lis, ""))

  elseif wt == "counter" then
    return string.format('<div style="text-align:center;padding:12px;"><div style="font-size:52px;font-weight:700;color:%s;line-height:1.1;">%s%s%s</div><div style="font-size:15px;color:%s;margin-top:6px;">%s</div></div>',
      escape_html(s.number_color or "#B7084E"), escape_html(tostring(s.prefix or "")), escape_html(tostring(s.ending_number or "100")), escape_html(tostring(s.suffix or "")),
      escape_html(s.title_color or "#55595c"), escape_html(s.title or ""))

  elseif wt == "progress" then
    local pct = to_num((type(s.percent) == "table" and s.percent.size) or s.percent, 50)
    if pct < 0 then pct = 0 end
    if pct > 100 then pct = 100 end
    return string.format('<div style="margin-bottom:14px;"><div style="font-size:13px;font-weight:500;color:#495157;margin-bottom:6px;">%s</div><div style="background:%s;height:30px;border-radius:3px;overflow:hidden;"><div style="width:%s%%;background:%s;color:#fff;height:100%%;display:flex;align-items:center;justify-content:space-between;padding:0 12px;font-size:12px;"><span>%s</span><span>%s%%</span></div></div></div>',
      escape_html(s.title or ""), escape_html(s.bar_bg_color or "#eceeef"), tostring(pct), escape_html(s.bar_color or "#39b54a"),
      escape_html(s.inner_text or ""), tostring(pct))

  elseif wt == "testimonial" then
    return string.format('<div style="text-align:%s;padding:12px;"><p style="font-style:italic;font-size:16px;line-height:1.65;color:#55595c;margin:0 0 16px;">"%s"</p><div><strong>%s</strong><div style="font-size:12px;color:#818a91;">%s</div></div></div>',
      escape_html(s.align or "center"), escape_html(s.testimonial_content or s.content or ""),
      escape_html(s.testimonial_name or s.name or ""), escape_html(s.testimonial_job or s.job or ""))

  elseif wt == "tabs" then
    local tabs = s.tabs or {}
    if #tabs == 0 then tabs = {{tab_title="Tab 1", tab_content=""}} end
    local headers = {}
    local bodies = {}
    for i, t in ipairs(tabs) do
      local active = (i == 1)
      table.insert(headers, string.format('<button type="button" class="emb-tabs-header-btn %s" data-tab-idx="%s">%s</button>', active and "active" or "", i-1, escape_html(t.tab_title or ("Tab "..i))))
      table.insert(bodies, string.format('<div class="emb-tab-panel" style="display:%s;padding:12px 0;">%s</div>', active and "block" or "none", rich_text(t.tab_content or "")))
    end
    return string.format('<div class="emb-tabs" style="--emb-tab-accent:%s;"><div class="emb-tabs-headers">%s</div><div class="emb-tabs-panels">%s</div></div>',
      escape_html(s.accent_color or "#B7084E"), table.concat(headers, ""), table.concat(bodies, ""))

  elseif wt == "accordion" or wt == "toggle" then
    local items = s.items or s.tabs or {}
    local out = {}
    local is_toggle = (wt == "toggle")
    local attr = is_toggle and "data-toggle-idx" or "data-acc-idx"
    for i, it in ipairs(items) do
      local open = (i == 1)
      local title = it.title or it.tab_title or ("Item " .. i)
      local content = it.content or it.tab_content or ""
      table.insert(out, string.format('<div class="emb-acc-item"><button type="button" class="emb-acc-title %s" %s="%s" aria-expanded="%s" style="width:100%%;text-align:left;background:none;border:1px solid #e6e9ec;padding:10px 12px;cursor:pointer;color:%s;"><span>%s</span></button><div class="emb-acc-body" style="display:%s;padding:10px 12px;border:1px solid #e6e9ec;border-top:0;">%s</div></div>',
        open and "active" or "", attr, i-1, open and "true" or "false", escape_html(s.accent_color or "#495157"), escape_html(title), open and "block" or "none", rich_text(content)))
    end
    return string.format('<div class="emb-accordion" data-acc-mode="%s">%s</div>', is_toggle and "toggle" or "accordion", table.concat(out, ""))

  elseif wt == "social-icons" then
    local items = s.items or s.social_icon_list or {}
    local radius = "4px"
    if s.shape == "circle" then radius = "50%" elseif s.shape == "square" then radius = "0px" end
    local box = to_num(s.size, 18) + 18
    local icons = {}
    for _, it in ipairs(items) do
      local href = (type(it.link) == "table" and it.link.url) or it.url or "#"
      local icon = (type(it.icon) == "table" and it.icon.value) or it.icon or it.social or "fa fa-share-alt"
      local color = it.color or "#495157"
      table.insert(icons, string.format('<a href="%s" style="display:inline-flex;align-items:center;justify-content:center;width:%spx;height:%spx;margin:0 4px;background:%s;color:#fff;border-radius:%s;font-size:%spx;text-decoration:none;"><i class="%s"></i></a>',
        escape_html(safe_url(href)), tostring(box), tostring(box), escape_html(color), radius, tostring(to_num(s.size, 18)), escape_html(icon)))
    end
    return string.format('<div style="text-align:%s;">%s</div>', escape_html(s.align or "center"), table.concat(icons, ""))

  elseif wt == "alert" then
    local map = {
      info={"#d9edf7","#bce8f1","#31708f"},
      success={"#dff0d8","#d6e9c6","#3c763d"},
      warning={"#fcf8e3","#faebcc","#8a6d3b"},
      danger={"#f2dede","#ebccd1","#a94442"},
    }
    local colors = map[s.alert_type or "info"] or map.info
    return string.format('<div style="padding:14px 18px;background:%s;border-left:5px solid %s;color:%s;border-radius:2px;"><div style="font-weight:700;margin-bottom:4px;">%s</div><div style="font-size:13px;">%s</div></div>',
      colors[1], colors[2], colors[3], escape_html(s.alert_title or "Alert"), escape_html(s.alert_description or ""))

  elseif wt == "audio" then
    local src = (type(s.link) == "table" and s.link.url) or s.url or ""
    return string.format('<audio controls src="%s" style="width:100%%;"></audio>', escape_html(safe_url(src)))

  elseif wt == "html" then
    return string.format('<div class="emb-html">%s</div>', s.html or "")

  elseif wt == "shortcode" then
    return string.format('<div class="emb-shortcode">%s</div>', escape_html(s.shortcode or ""))

  elseif wt == "menu-anchor" then
    return string.format('<div id="%s"></div>', escape_html(s.anchor or ""))

  elseif wt == "star-rating" then
    local rating = to_num(s.rating, 4)
    local max = to_num(s.max, 5)
    local out = {}
    for i=1,max do
      table.insert(out, string.format('<span style="color:%s;">%s</span>', escape_html(s.color or "#f0ad4e"), i <= rating and "★" or "☆"))
    end
    return string.format('<div style="font-size:%spx;text-align:%s;">%s</div>', tostring(to_num(s.size, 20)), escape_html(s.align or "left"), table.concat(out, ""))

  elseif wt == "banner-slider" then
    local slides = s.slides or {}
    if #slides == 0 then
      return '<div class="emb-banner-slider" style="min-height:300px;background:#495157;color:#fff;display:flex;align-items:center;justify-content:center;">Banner Slider</div>'
    end
    local first = slides[1] or {}
    local bg = first.bg_image or ""
    local title = first.title or ""
    local subtitle = first.subtitle or ""
    local cta = first.cta_text or ""
    local cta_link = (type(first.cta_link) == "table" and first.cta_link.url) or first.cta_link or "#"
    local cta_html = ""
    if cta ~= "" then
      cta_html = string.format('<a href="%s" style="display:inline-block;margin-top:16px;background:#39b54a;color:#fff;padding:10px 20px;border-radius:3px;text-decoration:none;">%s</a>', escape_html(safe_url(cta_link)), escape_html(cta))
    end
    return string.format('<div class="emb-banner-slider" style="position:relative;min-height:360px;background-image:url(%s);background-size:cover;background-position:center;display:flex;align-items:center;justify-content:center;"><div style="background:rgba(0,0,0,0.35);padding:40px;text-align:center;color:#fff;max-width:800px;"><h2 style="margin:0 0 10px;font-size:40px;">%s</h2><p style="margin:0;font-size:18px;">%s</p>%s</div></div>',
      escape_html(safe_url(bg)), escape_html(title), escape_html(subtitle), cta_html)
  end

  -- Fallback for unknown widgets
  local content = s.title or s.text or s.editor or widget.content or ""
  if content ~= "" then
    return string.format('<div class="emb-widget-fallback">%s</div>', escape_html(content))
  end
  return '<div class="emb-widget-fallback"></div>'
end

local render_node

local function render_widget_node(el)
  local s = get_settings(el)
  if s.hidden then return "" end
  local cls = merge_classes("emb-widget-node " .. vis_class(s), "")
  local inner = render_widget(el)
  return string.format('<div class="%s"%s>%s</div>', escape_html(cls), id_attr(el), inner)
end

local function render_column(col)
  local s = get_settings(col)
  if s.hidden then return "" end
  local width = to_num(col.width or s._column_size, 100)
  if width <= 0 then width = 100 end
  local padding = to_num(s.padding, 12)
  local children = get_children(col)
  local widgets_html = {}
  for _, w in ipairs(children) do
    local html = render_node(w)
    if html ~= "" then table.insert(widgets_html, html) end
  end
  local cls = merge_classes("emb-column " .. vis_class(s), "")
  local style = string.format("flex:0 0 %s%%;max-width:%s%%;padding:%spx;box-sizing:border-box;display:flex;flex-direction:column;gap:8px;min-width:0;",
    tostring(width), tostring(width), tostring(padding))
  return string.format('<div class="%s"%s style="%s">%s</div>', escape_html(cls), id_attr(col), style, table.concat(widgets_html, "\n"))
end

local function render_section(sec)
  local s = get_settings(sec)
  if s.hidden then return "" end

  local pad_top = to_num(s.padding_top, 40)
  local pad_right = to_num(s.padding_right, 24)
  local pad_bottom = to_num(s.padding_bottom, 40)
  local pad_left = to_num(s.padding_left, 24)

  local bg = ""
  if s.background_gradient and s.background_gradient ~= "" then
    bg = string.format("background:linear-gradient(135deg, %s 0%%, %s 100%%);", s.background_color or "#495157", s.background_gradient)
  else
    bg = string.format("background:%s;", s.background_color or "transparent")
  end
  local pad = string.format("padding:%spx %spx %spx %spx;", tostring(pad_top), tostring(pad_right), tostring(pad_bottom), tostring(pad_left))

  local top_shape = ""
  if s.shape_divider_top and s.shape_divider_top ~= "none" then
    local flip = s.shape_divider_top_flip and " flip" or ""
    top_shape = string.format('<div class="emb-shape-divider top%s" data-shape="%s" data-color="%s" data-height="%s"></div>',
      flip, escape_html(s.shape_divider_top), escape_html(s.shape_divider_top_color or "#ffffff"), tostring(to_num(s.shape_divider_top_height, 40)))
  end
  local bot_shape = ""
  if s.shape_divider_bottom and s.shape_divider_bottom ~= "none" then
    local flip = s.shape_divider_bottom_flip and " flip" or ""
    bot_shape = string.format('<div class="emb-shape-divider bottom%s" data-shape="%s" data-color="%s" data-height="%s"></div>',
      flip, escape_html(s.shape_divider_bottom), escape_html(s.shape_divider_bottom_color or "#ffffff"), tostring(to_num(s.shape_divider_bottom_height, 40)))
  end

  local children = get_children(sec)
  local cols_html = {}
  for _, col in ipairs(children) do
    local ct = get_el_type(col)
    if ct == "column" then
      table.insert(cols_html, render_column(col))
    else
      -- tolerate widgets directly under section
      table.insert(cols_html, render_node(col))
    end
  end

  local container_class = "emb-section-container boxed"
  local container_style = "display:flex;flex-wrap:wrap;max-width:1140px;margin:0 auto;"
  if s.content_width == "full" then
    container_class = "emb-section-container"
    container_style = "display:flex;flex-wrap:wrap;max-width:none;margin:0;"
  end
  local cls = merge_classes("emb-section " .. vis_class(s), "")
  return string.format('<section class="%s"%s style="position:relative;%s%s">%s<div class="%s" style="%s">%s</div>%s</section>',
    escape_html(cls), id_attr(sec), bg, pad, top_shape, container_class, container_style, table.concat(cols_html, "\n"), bot_shape)
end

render_node = function(el)
  if not el then return "" end
  local t = get_el_type(el)
  if t == "section" then
    return render_section(el)
  elseif t == "column" then
    return render_column(el)
  elseif t == "widget" then
    return render_widget_node(el)
  end

  -- generic container fallback
  local children = get_children(el)
  local inner = {}
  for _, c in ipairs(children) do
    table.insert(inner, render_node(c))
  end
  local tag = el.tag or "div"
  local cls = classes_str(el)
  local style = el.inline_style or ""
  return string.format('<%s class="%s"%s%s>%s</%s>', escape_html(tag), escape_html(cls), id_attr(el), style_attr(style), table.concat(inner, "\n"), escape_html(tag))
end

local MENU_TYPES = { link=true, dropdown=true, flyout=true, half_mega=true, mega=true, columns=true }

local function resolve_item_type(it)
  if it.menu_type and MENU_TYPES[it.menu_type] then return it.menu_type end
  local cols = it.columns or {}
  if #cols > 0 then return "mega" end
  local kids = it.children or {}
  for _, c in ipairs(kids) do
    if c.children and #c.children > 0 then return "flyout" end
  end
  if #kids > 0 then return "dropdown" end
  return "link"
end

local function render_rich_link(item)
  local icon = item.icon
  local icon_html = icon and icon ~= ""
    and string.format('<i class="%s emb-sh-link-icon" aria-hidden="true"></i>', escape_html(icon)) or ""
  local tag = item.highlight or item.tag or ""
  local tag_html = tag ~= ""
    and string.format('<span class="emb-sh-tag">%s</span>', escape_html(tag)) or ""
  local desc_html = item.description and item.description ~= ""
    and string.format('<span class="emb-sh-link-desc">%s</span>', escape_html(item.description)) or ""
  return string.format('%s<span class="emb-sh-link-text"><span class="emb-sh-link-title">%s%s</span>%s</span>',
    icon_html, escape_html(item.label or ""), tag_html, desc_html)
end

local function render_flyout_nodes(nodes, depth)
  if type(nodes) ~= "table" or #nodes == 0 or depth > 3 then return "" end
  local out = {}
  for _, n in ipairs(nodes) do
    if n and n.label then
      local kids = type(n.children) == "table" and n.children or {}
      local has_kids = #kids > 0 and depth < 3
      local arrow = has_kids and '<i class="fa fa-angle-right emb-sh-sub-arrow" aria-hidden="true"></i>' or ""
      local sub = has_kids
        and string.format('<ul class="emb-sh-flyout-sub">%s</ul>', render_flyout_nodes(kids, depth + 1)) or ""
      table.insert(out, string.format('<li%s><a href="%s">%s%s</a>%s</li>',
        has_kids and ' class="has-fly-sub"' or "",
        escape_html(safe_url(n.url)), render_rich_link(n), arrow, sub))
    end
  end
  return table.concat(out, "")
end

local function render_mega_columns_html(item, mtype)
  local cols = {}
  for _, c in ipairs(type(item.columns) == "table" and item.columns or {}) do
    if c and (c.title or (type(c.links) == "table" and #c.links > 0)) then
      table.insert(cols, c)
    end
  end
  local promo = nil
  if type(item.featured) == "table" and item.featured.enabled
    and (item.featured.title or item.featured.image_url) then
    promo = item.featured
  end
  local col_count = math.max(1, math.min(4, #cols > 0 and #cols or 1))

  local cols_inner = {}
  for _, col in ipairs(cols) do
    local title = col.title and col.title ~= ""
      and string.format('<h4 class="emb-sh-mega-col-title">%s</h4>', escape_html(col.title)) or ""
    local links = {}
    for _, l in ipairs(type(col.links) == "table" and col.links or {}) do
      if l and l.label then
        table.insert(links, string.format('<li><a href="%s">%s</a></li>', escape_html(safe_url(l.url)), render_rich_link(l)))
      end
    end
    table.insert(cols_inner, string.format('<div class="emb-sh-mega-col">%s<ul class="emb-sh-mega-links">%s</ul></div>',
      title, table.concat(links, "")))
  end

  local promo_html = ""
  if promo then
    local img = promo.image_url and promo.image_url ~= ""
      and string.format('<img class="emb-sh-promo-img" src="%s" alt="%s" />', escape_html(safe_url(promo.image_url)), escape_html(promo.title or "")) or ""
    local title = promo.title and promo.title ~= ""
      and string.format('<h5 class="emb-sh-promo-title">%s</h5>', escape_html(promo.title)) or ""
    local desc = promo.description and promo.description ~= ""
      and string.format('<p class="emb-sh-promo-desc">%s</p>', escape_html(promo.description)) or ""
    local cta = promo.cta_text and promo.cta_text ~= ""
      and string.format('<a class="emb-sh-promo-cta" href="%s">%s <i class="fa fa-arrow-right" aria-hidden="true"></i></a>',
        escape_html(safe_url(promo.cta_url)), escape_html(promo.cta_text)) or ""
    promo_html = string.format('<div class="emb-sh-promo">%s<div class="emb-sh-promo-body">%s%s%s</div></div>',
      img, title, desc, cta)
  end

  local grid_cols = promo and (mtype == "half_mega" and "1.5fr 1fr" or "2.2fr 1fr") or "1fr"
  local cols_grid = mtype == "half_mega" and math.min(2, col_count) or col_count
  local inner_cols = #cols_inner > 0 and table.concat(cols_inner, "")
    or '<div style="font-size:12px;opacity:0.6;">Add columns in Menu Builder</div>'

  return string.format('<div class="emb-sh-mega-inner" style="grid-template-columns:%s;"><div class="emb-sh-mega-cols" style="grid-template-columns:repeat(%s, minmax(0, 1fr));">%s</div>%s</div>',
    grid_cols, tostring(cols_grid), inner_cols, promo_html)
end

local function render_desktop_menu_item(it, idx)
  local mtype = resolve_item_type(it)
  local icon_html = (it.icon and it.icon ~= "")
    and string.format('<i class="%s emb-sh-nav-icon" aria-hidden="true"></i>', escape_html(it.icon)) or ""
  local tag_html = it.highlight and it.highlight ~= ""
    and string.format('<span class="emb-sh-tag">%s</span>', escape_html(it.highlight)) or ""
  local kids = {}
  for _, c in ipairs(type(it.children) == "table" and it.children or {}) do
    if c and c.label then table.insert(kids, c) end
  end
  local cols = type(it.columns) == "table" and it.columns or {}
  local has_mega = (mtype == "mega" or mtype == "half_mega" or mtype == "columns")
    and (#cols > 0 or (type(it.featured) == "table" and it.featured.enabled))
  local has_drop = mtype == "dropdown" and #kids > 0
  local has_flyout = mtype == "flyout" and #kids > 0
  local has_panel = has_mega or has_drop or has_flyout

  local li_classes = {}
  if has_panel then table.insert(li_classes, "has-panel") end
  if mtype == "mega" and has_panel then table.insert(li_classes, "is-mega-host") end
  table.insert(li_classes, "item-type-" .. mtype)

  local caret = has_panel and '<i class="fa fa-angle-down emb-sh-caret" aria-hidden="true"></i>' or ""
  local panel_html = ""
  if has_drop then
    local sub = {}
    for _, ch in ipairs(kids) do
      table.insert(sub, string.format('<li><a href="%s">%s</a></li>', escape_html(safe_url(ch.url)), render_rich_link(ch)))
    end
    panel_html = string.format('<ul class="emb-sh-panel emb-sh-sub">%s</ul>', table.concat(sub, ""))
  elseif has_flyout then
    panel_html = string.format('<ul class="emb-sh-panel emb-sh-flyout">%s</ul>', render_flyout_nodes(kids, 1))
  elseif has_mega then
    local panel_cls = mtype == "mega" and "emb-sh-panel emb-sh-mega"
      or (mtype == "half_mega" and "emb-sh-panel emb-sh-half-mega" or "emb-sh-panel emb-sh-columns-panel")
    panel_html = string.format('<div class="%s">%s</div>', panel_cls, render_mega_columns_html(it, mtype))
  end

  local aria = has_panel and ' aria-haspopup="true" aria-expanded="false"' or ""
  return string.format('<li class="%s" data-emb-nav-idx="%s"><a href="%s"%s>%s<span>%s</span>%s%s</a>%s</li>',
    escape_html(table.concat(li_classes, " ")), tostring(idx),
    escape_html(safe_url(it.url)), aria, icon_html, escape_html(it.label or ""), tag_html, caret, panel_html)
end

local function render_mobile_menu_items(items)
  local out = {}
  for idx, it in ipairs(type(items) == "table" and items or {}) do
    if it and it.label then
      local mtype = resolve_item_type(it)
      local icon_html = (it.icon and it.icon ~= "")
        and string.format('<i class="%s" style="opacity:0.75;width:16px;text-align:center;" aria-hidden="true"></i>', escape_html(it.icon)) or ""
      local tag_html = it.highlight and it.highlight ~= ""
        and string.format('<span class="emb-sh-tag">%s</span>', escape_html(it.highlight)) or ""
      local sub_rows = {}
      if mtype == "mega" or mtype == "half_mega" or mtype == "columns" then
        for _, col in ipairs(type(it.columns) == "table" and it.columns or {}) do
          if col.title and col.title ~= "" then
            table.insert(sub_rows, string.format('<li class="emb-sh-drawer-sub-group">%s</li>', escape_html(col.title)))
          end
          for _, l in ipairs(type(col.links) == "table" and col.links or {}) do
            if l and l.label then
              local lic = l.icon and l.icon ~= ""
                and string.format('<i class="%s" aria-hidden="true"></i>', escape_html(l.icon)) or ""
              table.insert(sub_rows, string.format('<li><a href="%s">%s%s</a></li>', escape_html(safe_url(l.url)), lic, escape_html(l.label)))
            end
          end
        end
      else
        for _, ch in ipairs(type(it.children) == "table" and it.children or {}) do
          if ch and ch.label then
            local cic = ch.icon and ch.icon ~= ""
              and string.format('<i class="%s" aria-hidden="true"></i>', escape_html(ch.icon)) or ""
            local nested = {}
            for _, g in ipairs(type(ch.children) == "table" and ch.children or {}) do
              if g and g.label then
                table.insert(nested, string.format('<li><a href="%s">%s</a></li>', escape_html(safe_url(g.url)), escape_html(g.label)))
              end
            end
            local nested_html = #nested > 0
              and string.format('<ul class="emb-sh-drawer-sub" style="padding-left:14px;">%s</ul>', table.concat(nested, "")) or ""
            table.insert(sub_rows, string.format('<li><a href="%s">%s%s</a>%s</li>', escape_html(safe_url(ch.url)), cic, escape_html(ch.label), nested_html))
          end
        end
      end
      local has_sub = #sub_rows > 0
      local acc_btn = has_sub
        and '<button type="button" class="emb-sh-acc-btn" data-emb-acc-toggle aria-label="Expand submenu"><i class="fa fa-angle-down" aria-hidden="true"></i></button>' or ""
      local sub_wrap = has_sub
        and string.format('<div class="emb-sh-drawer-sub-wrap"><ul class="emb-sh-drawer-sub">%s</ul></div>', table.concat(sub_rows, "")) or ""
      table.insert(out, string.format('<li class="emb-sh-drawer-item" data-emb-mob-idx="%s"><div class="emb-sh-drawer-row"><a href="%s">%s<span>%s</span>%s</a>%s</div>%s</li>',
        tostring(idx), escape_html(safe_url(it.url)), icon_html, escape_html(it.label), tag_html, acc_btn, sub_wrap))
    end
  end
  return table.concat(out, "")
end

local function render_header(h)
  h = h or {}
  if h.enabled == false then return "" end
  local ms = h.menu_settings or {}
  local classes = {
    "emb-site-header",
    "layout-" .. (h.layout or "classic"),
    h.width_mode == "full" and "is-fullwidth" or "is-boxed",
    h.sticky and "is-sticky" or "",
    h.has_border and "has-border" or "",
    h.transparent_overlay and "is-transparent" or "",
    "trigger-" .. (ms.trigger_mode or "hover"),
    "anim-" .. (ms.panel_animation or "fade-up"),
    "mobile-mode-" .. (ms.mobile_mode or "slide-right"),
    "nav-align-" .. (ms.menu_align or "center"),
    ms.hover_underline and "has-hover-line" or "",
    ms.desktop_fullscreen_toggle and "has-desktop-overlay-btn" or ""
  }
  local cls = {}
  for _, c in ipairs(classes) do
    if c and c ~= "" then table.insert(cls, c) end
  end
  local style = string.format(
    "--sh-bg:%s;--sh-text:%s;--sh-accent:%s;--sh-border:%s;--sh-scrolled-bg:%s;--sh-scrolled-text:%s;--sh-height:%spx;--sh-topbar-bg:%s;--sh-topbar-text:%s;--sh-menu-gap:%spx;--sh-menu-size:%spx;--sh-panel-bg:%s;--sh-panel-text:%s;--sh-panel-muted:%s;--sh-panel-border:%s;--sh-panel-radius:%spx;",
    escape_html(h.bg_color or "#ffffff"),
    escape_html(h.text_color or "#2d343a"),
    escape_html(h.accent_color or "#B7084E"),
    escape_html(h.border_color or "#e6e9ec"),
    escape_html(h.scrolled_bg or "#ffffff"),
    escape_html(h.scrolled_text_color or "#2d343a"),
    tostring(to_num(h.height, 70)),
    escape_html(h.top_bar_bg or "#1c1d21"),
    escape_html(h.top_bar_color or "#f1f3f5"),
    tostring(to_num(ms.gap, 26)),
    tostring(to_num(ms.font_size, 14)),
    escape_html(ms.panel_bg or "#ffffff"),
    escape_html(ms.panel_text or "#2d343a"),
    escape_html(ms.panel_muted or "#6d7882"),
    escape_html(ms.panel_border or "#e6e9ec"),
    tostring(to_num(ms.panel_radius, 6))
  )

  local topbar = ""
  if h.top_bar_enabled and h.top_bar_text and h.top_bar_text ~= "" then
    topbar = string.format('<div class="emb-sh-topbar">%s</div>', escape_html(h.top_bar_text))
  end
  local brand = string.format('<a class="emb-sh-brand" href="%s">%s<span>%s</span></a>',
    escape_html(safe_url(h.brand_link or "/")),
    h.logo_url and string.format('<img src="%s" alt="%s" />', escape_html(safe_url(h.logo_url)), escape_html(h.brand_name or "")) or "",
    escape_html(h.brand_name or "Embroidery"))

  local nav_items = {}
  local mobile_items = {}
  local menu_items = h.menu_items or {}
  for idx, it in ipairs(menu_items) do
    table.insert(nav_items, render_desktop_menu_item(it, idx))
  end
  mobile_items = render_mobile_menu_items(menu_items)

  local nav = string.format('<div class="emb-sh-nav-wrap"><ul class="emb-sh-nav">%s</ul></div>', table.concat(nav_items, ""))
  local cta = (h.show_cta ~= false and h.cta_text and h.cta_text ~= "")
    and string.format('<a class="emb-sh-cta emb-sh-cta-desktop" href="%s">%s</a>', escape_html(safe_url(h.cta_link)), escape_html(h.cta_text)) or ""
  local burger = '<button type="button" class="emb-sh-burger" data-emb-burger aria-label="Toggle menu" aria-expanded="false"><i class="fa fa-bars" aria-hidden="true"></i></button>'

  local inner = brand .. (ms.desktop_fullscreen_toggle and "" or nav) .. '<div class="emb-sh-actions">' .. cta .. burger .. '</div>'
  if h.layout == "minimal" then
    inner = '<div class="emb-sh-main">' .. brand .. (ms.desktop_fullscreen_toggle and "" or nav) .. '</div><div class="emb-sh-actions">' .. cta .. burger .. '</div>'
  elseif h.layout == "split" then
    inner = (ms.desktop_fullscreen_toggle and '<div></div>' or nav) .. brand .. '<div class="emb-sh-actions">' .. cta .. burger .. '</div>'
  elseif h.layout == "centered" then
    inner = brand .. (ms.desktop_fullscreen_toggle and "" or nav) .. '<div class="emb-sh-actions">' .. burger .. '</div>'
  end

  local overlay_head = string.format('<div class="emb-sh-overlay-head">%s<button type="button" class="emb-sh-overlay-close" data-emb-overlay-close aria-label="Close menu"><i class="fa fa-times" aria-hidden="true"></i></button></div>', brand)
  local drawer_cta = (h.show_cta ~= false and h.cta_text and h.cta_text ~= "")
    and string.format('<a class="emb-sh-cta" style="width:100%%;max-width:320px;" href="%s">%s</a>', escape_html(safe_url(h.cta_link)), escape_html(h.cta_text)) or ""
  local drawer = string.format('<div class="emb-sh-backdrop" data-emb-backdrop></div><div class="emb-sh-drawer" data-emb-drawer role="dialog" aria-label="Navigation menu">%s<div class="emb-sh-drawer-scroll"><ul class="emb-sh-drawer-list">%s</ul>%s</div></div>',
    overlay_head, mobile_items, drawer_cta)

  return string.format('<header class="%s" style="%s" data-emb-header data-emb-breakpoint="%s" data-emb-trigger="%s" data-emb-mobile-mode="%s">%s<div class="emb-sh-inner">%s</div>%s</header>',
    escape_html(table.concat(cls, " ")), style,
    tostring(to_num(ms.breakpoint, 960)),
    escape_html(ms.trigger_mode or "hover"),
    escape_html(ms.mobile_mode or "slide-right"),
    topbar, inner, drawer)
end

local function render_footer(f)
  f = f or {}
  if f.enabled == false then return "" end
  local classes = {
    "emb-site-footer",
    "layout-" .. (f.layout or "columns-4"),
    f.width_mode == "full" and "is-fullwidth" or "is-boxed",
    f.has_border and "has-border" or ""
  }
  local cls = {}
  for _, c in ipairs(classes) do
    if c and c ~= "" then table.insert(cls, c) end
  end
  local style = string.format("--sf-bg:%s;--sf-bottom-bg:%s;--sf-text:%s;--sf-heading:%s;--sf-accent:%s;--sf-border:%s;",
    escape_html(f.bg_color or "#1c1d21"),
    escape_html(f.bottom_bg or "#151619"),
    escape_html(f.text_color or "#c9cfd6"),
    escape_html(f.heading_color or "#ffffff"),
    escape_html(f.accent_color or "#B7084E"),
    escape_html(f.border_color or "#2c2f36"))

  local brand = string.format('<a class="emb-sf-brand" href="/">%s<span>%s</span></a>',
    f.logo_url and string.format('<img src="%s" alt="%s" />', escape_html(safe_url(f.logo_url)), escape_html(f.brand_name or "")) or "",
    escape_html(f.brand_name or "Embroidery"))
  local socials = {}
  if f.show_socials ~= false then
    for _, so in ipairs(f.socials or {}) do
      table.insert(socials, string.format('<a class="emb-sf-social" href="%s" aria-label="%s"><i class="%s" aria-hidden="true"></i></a>',
        escape_html(safe_url(so.url)), escape_html(so.label or "Social"), escape_html(so.icon or "fa fa-link")))
    end
  end
  local socials_html = #socials > 0 and string.format('<div class="emb-sf-socials">%s</div>', table.concat(socials, "")) or ""
  local desc = f.description and f.description ~= ""
    and string.format('<p class="emb-sf-desc">%s</p>', escape_html(f.description)) or ""

  local cols_html = {}
  local limit = (f.layout == "columns-3") and 2 or 3
  local columns = f.columns or {}
  for i = 1, math.min(limit, #columns) do
    local col = columns[i]
    local links = {}
    for _, l in ipairs(col.links or {}) do
      table.insert(links, string.format('<li><a href="%s">%s</a></li>', escape_html(safe_url(l.url)), escape_html(l.label or "")))
    end
    table.insert(cols_html, string.format('<div><h4 class="emb-sf-col-title">%s</h4><ul class="emb-sf-links">%s</ul></div>',
      escape_html(col.title or ""), table.concat(links, "")))
  end

  return string.format('<footer class="%s" style="%s" data-emb-footer><div class="emb-sf-inner"><div class="emb-sf-grid"><div>%s%s%s</div>%s</div></div><div class="emb-sf-bottom"><div class="emb-sf-bottom-inner"><span>%s</span><span style="opacity:0.75;">Built with Embroidery</span></div></div></footer>',
    escape_html(table.concat(cls, " ")), style, brand, desc, socials_html, table.concat(cols_html, ""), escape_html(f.copyright or ""))
end

function M.render(template, ctx)
  ctx = ctx or {}
  local title = ctx.title or "Embroidery Storefront"
  local doc_root = ctx.document_root or "public"
  local elements = ctx.elements or {}
  local settings = ctx.settings or {}
  local page_bg = (settings.page_background and settings.page_background ~= "" and settings.page_background) or "#ffffff"
  local chrome = ctx.siteChrome or {}
  local schemes = ctx.globalSchemes or {}
  local scheme_vars = ""
  if schemes.colors then
    local c = schemes.colors
    scheme_vars = string.format("--emb-primary:%s;--emb-secondary:%s;--emb-text:%s;--emb-accent:%s;",
      escape_html(c.primary or "#495157"), escape_html(c.secondary or "#6d7882"),
      escape_html(c.text or "#55595c"), escape_html(c.accent or "#B7084E"))
  end

  -- Try Luma template file first (if present)
  if ok and luma and luma.render_file then
    local tpl_path = string.format("%s/templates/%s.luma", THEME_DIR, template)
    local f = io.open(tpl_path, "r")
    if f then
      f:close()
      local ok_render, html = pcall(function()
        return luma.render_file(tpl_path, ctx)
      end)
      if ok_render and type(html) == "string" and html ~= "" then
        return html
      end
    end
  end

  local rendered = {}
  for _, el in ipairs(elements) do
    local html = render_node(el)
    if html ~= "" then table.insert(rendered, html) end
  end

  local body_html = table.concat(rendered, "\n")
  if body_html == "" then
    body_html = '<section class="emb-section" style="padding:40px 24px;background:transparent;"><div class="emb-section-container boxed" style="display:flex;flex-wrap:wrap;max-width:1140px;margin:0 auto;"><div class="emb-column" style="flex:0 0 100%;max-width:100%;padding:12px;box-sizing:border-box;"><div class="emb-widget-node"><div class="emb-richtext" style="color:#6d7882;font-size:15px;line-height:1.65;">No content yet.</div></div></div></div></section>'
  end

  return string.format([[<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="UTF-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1.0" />
  <title>%s</title>
  <link rel="icon" type="image/svg+xml" href="/assets/images/vibe-logo-mark.svg" />
  <link rel="stylesheet" href="https://fonts.googleapis.com/css?family=Roboto:300,400,500,600,700|Roboto+Slab:400,700|Open+Sans:400,600,700|Lato:400,700|Montserrat:500,700|Merriweather:400,700|Playfair+Display:400,700&display=swap" />
  <link rel="stylesheet" href="/assets/lib/eicons/css/embroidery-icons.min.css" />
  <link rel="stylesheet" href="/assets/lib/font-awesome/css/font-awesome.min.css" />
  <link rel="stylesheet" href="/assets/lib/animate.css/animate.min.css" />
  <link rel="stylesheet" href="/assets/css/frontend.min.css" />
  <link rel="stylesheet" href="/studio.css" />
  <link rel="stylesheet" href="/site-chrome.css" />
  <link rel="stylesheet" href="/themes/%s/menu.css" />
  <link rel="stylesheet" href="/banner-slider.css" />
  <style>
    html, body { margin: 0; padding: 0; height: auto; min-height: 100%%; overflow: auto; background: %s; %s }
    .emb-section-container.boxed { max-width: 1140px; margin: 0 auto; }
    .emb-shape-divider { position: absolute; left: 0; width: 100%%; overflow: hidden; line-height: 0; }
    .emb-shape-divider.top { top: 0; }
    .emb-shape-divider.bottom { bottom: 0; transform: rotate(180deg); }
    .emb-shape-divider.flip { transform: scaleX(-1); }
    .emb-shape-divider.bottom.flip { transform: rotate(180deg) scaleX(-1); }
    .emb-shape-divider svg { display: block; width: 100%%; height: 40px; }
    @media (max-width: 767px) {
      .emb-column { flex: 0 0 100%% !important; max-width: 100%% !important; }
    }
  </style>
</head>
<body>
%s
  <main id="emb-ssr-root">
%s
  </main>
%s
  <script src="/site-chrome.js" defer></script>
  <script src="/widgets-frontend.js" defer></script>
  <script>document.addEventListener('DOMContentLoaded', function(){ if (window.EmbroiderySiteChrome) window.EmbroiderySiteChrome.initAll(document); });</script>
</body>
</html>]], escape_html(title), escape_html(ctx.theme or ACTIVE_THEME or "default"),
    escape_html(page_bg), escape_html(scheme_vars),
    ((settings.show_header ~= false) and render_header(chrome.header) or ""),
    body_html,
    ((settings.show_footer ~= false) and render_footer(chrome.footer) or ""))
end

return M
