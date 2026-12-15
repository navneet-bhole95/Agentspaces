; framework python
(import_from_statement module_name: (dotted_name) @evidence (#eq? @evidence "django.urls")
 name: (dotted_name) @fn (#eq? @fn "path"))
(call function: (identifier) @fn (#eq? @fn "path")
 arguments: (argument_list . (string (string_content) @path) . (identifier) @handler))
