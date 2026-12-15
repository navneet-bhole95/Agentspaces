; python::LANGUAGE py pyi
(function_definition name: (identifier) @def) @scope
(class_definition name: (_) @type)
(call function: [(identifier) (attribute attribute: (_) @method)] @call)
(import_from_statement module_name: (_) @import)
(import_statement name: (_) @import)
