-- Lua OOP module: catalog/product registration + commerce primitives (product/variant/option/taxonomy/stock).
local Catalog = class("EmbroideryCatalog", embroidery.oop.ProductModule)

Catalog.id = "embroidery_catalog"
Catalog.name = "Embroidery Product Catalog"
Catalog.post_type = {
  slug = "embroidery_product",
  label = "Embroidery Product",
  plural_label = "Embroidery Products",
  supports = { "title", "editor", "thumbnail", "custom-fields", "variants" },
  public = true,
  show_in_admin = true,
  fields = {
    sku = { type = "string", label = "SKU" },
    stitch_count = { type = "number", label = "Stitch count" },
    thread_colors = { type = "array", label = "Thread colors" },
    base_price = { type = "number", label = "Base price" },
    compare_at_price = { type = "number", label = "Compare at price" },
    currency = { type = "string", label = "Currency", default = "USD" },
    status = { type = "enum", label = "Status", options = { "draft", "active", "archived" } },
    tax_category_id = { type = "string", label = "Tax category" },
    shipping_category_id = { type = "string", label = "Shipping category" },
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

  -- Variant / options (checkout/catalog primitives)
  self:register_post_type({
    slug = "product_variant",
    label = "Product Variant",
    plural_label = "Product Variants",
    public = false,
    show_in_admin = true,
    supports = { "custom-fields" },
    fields = {
      product_id = { type = "string", label = "Product" },
      sku = { type = "string", label = "SKU" },
      price = { type = "number", label = "Price" },
      compare_at_price = { type = "number", label = "Compare at price" },
      option_values = { type = "array", label = "Option values" },
      track_inventory = { type = "boolean", label = "Track inventory", default = true },
      weight = { type = "number" }, width = { type = "number" }, height = { type = "number" }, depth = { type = "number" },
    },
  })

  self:register_post_type({ slug = "option_type", label = "Option Type", plural_label = "Option Types", public = false, show_in_admin = true,
    fields = { name = { type = "string" }, presentation = { type = "string" }, position = { type = "number" } } })
  self:register_post_type({ slug = "option_value", label = "Option Value", plural_label = "Option Values", public = false, show_in_admin = true,
    fields = { option_type_id = { type = "string" }, name = { type = "string" }, presentation = { type = "string" }, position = { type = "number" } } })

  -- Taxonomy / category primitives
  self:register_post_type({ slug = "taxonomy", label = "Taxonomy", plural_label = "Taxonomies", public = false, show_in_admin = true,
    fields = { name = { type = "string" }, position = { type = "number" } } })
  self:register_post_type({ slug = "taxon", label = "Taxon", plural_label = "Taxons", public = true, show_in_admin = true,
    fields = { taxonomy_id = { type = "string" }, parent_id = { type = "string" }, name = { type = "string" }, permalink = { type = "string" }, position = { type = "number" } } })

  self:register_post_type({ slug = "stock_location", label = "Stock Location", plural_label = "Stock Locations", public = false, show_in_admin = true,
    fields = { name = { type = "string" }, active = { type = "boolean", default = true }, default = { type = "boolean" }, country = { type = "string" }, city = { type = "string" } } })

  self:add_action("catalog.ready", function(payload)
    payload.catalog = self.id
    return payload
  end, 10)
  return true
end

return Catalog()
