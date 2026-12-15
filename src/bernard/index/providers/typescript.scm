; typescript::LANGUAGE_TYPESCRIPT ts mts cts
[(function_declaration name: (_) @def) (method_definition name: (_) @def) (variable_declarator name: (identifier) @def value: [(arrow_function) (function_expression)])] @scope
(class_declaration name: (_) @type)
(call_expression function: [(identifier) (member_expression property: (_) @method)] @call)
(import_statement source: (string) @import)
(call_expression function: (identifier) @require (#eq? @require "require") arguments: (arguments (string) @import))
[(interface_declaration name: (_) @type) (type_alias_declaration name: (_) @type)]
