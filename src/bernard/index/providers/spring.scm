; framework java
(import_declaration (scoped_identifier) @evidence (#match? @evidence "^org[.]springframework[.]web[.]bind[.]annotation"))
(method_declaration (modifiers (annotation name: (identifier) @verb arguments: (annotation_argument_list (string_literal (string_fragment) @path)))) name: (identifier) @handler
 (#match? @verb "^(Get|Post|Put|Patch|Delete)Mapping$"))
