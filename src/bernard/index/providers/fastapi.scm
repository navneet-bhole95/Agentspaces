; framework python
(import_from_statement module_name: (dotted_name) @evidence (#eq? @evidence "fastapi"))
(decorated_definition (decorator (call function: (attribute attribute: (identifier) @verb)
 arguments: (argument_list . (string (string_content) @path))))
 definition: (function_definition name: (identifier) @handler)
 (#match? @verb "^(get|post|delete|patch|put|head|options)$"))
