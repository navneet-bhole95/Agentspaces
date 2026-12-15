; framework go
(import_spec path: (interpreted_string_literal) @evidence (#match? @evidence "github.com/gin-gonic/gin"))
(call_expression function: (selector_expression field: (field_identifier) @verb)
 arguments: (argument_list . (interpreted_string_literal) @path (identifier) @handler .)
 (#match? @verb "^(GET|POST|DELETE|PATCH|PUT|HEAD|OPTIONS)$"))
