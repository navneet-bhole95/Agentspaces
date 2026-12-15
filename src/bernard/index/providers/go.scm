; go::LANGUAGE go
[(function_declaration name: (_) @def) (method_declaration name: (_) @def)] @scope
(type_spec name: (_) @type)
(call_expression function: [(identifier) (selector_expression field: (_) @method)] @call)
(import_spec path: (_) @import)
