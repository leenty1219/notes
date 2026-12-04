---
title: "init(editing:migrationPlan:editor:prepareDocument:)"
path: /documentation/swiftui/documentgroup/init(editing:migrationplan:editor:preparedocument:)
url: https://developer.apple.com/documentation/swiftui/documentgroup/init(editing:migrationplan:editor:preparedocument:)
kind: init
module: SwiftData
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+"
---

# init(editing:migrationPlan:editor:prepareDocument:)

*Initializer*

Instantiates a document group for creating and editing documents described by the last `Schema` in the migration plan.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+

```swift
nonisolated init(editing contentType: UTType, migrationPlan: any SchemaMigrationPlan.Type, editor: @escaping () -> Content, prepareDocument: @escaping (ModelContext) -> Void = { _ in })
```

## Parameters

- `editing`: The content type of the document. It should conform to `UTType.package`.
- `migrationPlan`: The description of steps required to migrate older document versions so that they can be opened and edited. The last `VersionedSchema` in the plan is considered to be the current application schema.
- `editor`: The editing UI for the provided document.

## See Also

### Editing a document backed by a persistent store

- [`init(editing:contentType:editor:prepareDocument:)`](init(editing_contenttype_editor_preparedocument_)~34cfb6.md) — Instantiates a document group for creating and editing documents that store a specific model type.
