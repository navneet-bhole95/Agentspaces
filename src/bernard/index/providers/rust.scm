; rust::LANGUAGE rs
(function_item name: (identifier) @def) @scope
[(struct_item name: (_) @type) (enum_item name: (_) @type) (trait_item name: (_) @type)]
(call_expression function: [(identifier) (field_expression field: (_) @method) (scoped_identifier name: (_) @method)] @call)
(use_declaration argument: (_) @import)
(field_declaration name: (field_identifier) @field)
(field_expression field: (field_identifier) @reference)
; Macro arguments are token trees. Count dot-member spellings, never string contents.
(token_tree "." . (identifier) @reference)
