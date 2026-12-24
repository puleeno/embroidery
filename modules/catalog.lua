-- Lua OOP module: product / post type registration + hooks.
local Catalog = class("EmbroideryCatalog", embroidery.oop.ProductModule)

Catalog.id = "embroidery_catalog"
Catalog.name = "Embroidery Product Catalog"
Catalog.post_type = {
  slug = "embroidery_product",
  label = "Embroidery Product",
  plural_label = "Embroidery Products",
  supports = { "title", "editor", "thumbnail", "custom-fields" },
  public = true,
  show_in_admin = true,
  fields = {
    stitch_count = { type = "number", label = "Stitch count" },
    thread_colors = { type = "array", label = "Thread colors" },
    base_price = { type = "number", label = "Base price" },
  },
}

function Catalog:register(ctx)
  embroidery.oop.ProductModule.register(self, ctx)
  self:register_post_type({
    slug = "embroidery_gallery",
    label = "Embroidery Gallery",
    public = true,
    show_in_admin = true,
    supports = { "title", "thumbnail" },
  })
  self:add_action("catalog.ready", function(payload)
    payload.catalog = self.id
    return payload
  end, 10)
  return true
end

return Catalog()
