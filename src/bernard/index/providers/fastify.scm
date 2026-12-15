; framework javascript typescript tsx
(call_expression function: (member_expression object: (identifier) @receiver property: (property_identifier) @verb)
  arguments: (arguments . (string (string_fragment) @path) (identifier) @handler .)
  (#match? @verb "^(get|put|patch|post|delete|head|options)$"))
[(import_statement (import_clause (identifier) @factory) source: (string (string_fragment) @evidence) (#eq? @evidence "fastify"))
 (variable_declarator name: (identifier) @factory value: (call_expression function: (identifier) @req (#eq? @req "require") arguments: (arguments (string (string_fragment) @evidence))) (#eq? @evidence "fastify"))]
(variable_declarator name: (identifier) @instance value: (call_expression function: (identifier) @constructor))
