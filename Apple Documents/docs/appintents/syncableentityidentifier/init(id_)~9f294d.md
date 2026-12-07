---
title: "init(id:)"
path: /documentation/appintents/syncableentityidentifier/init(id:)
url: https://developer.apple.com/documentation/appintents/syncableentityidentifier/init(id:)
kind: init
module: App Intents
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# init(id:)

*Initializer*

Creates an identifier where the local and stable IDs are identical.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
init(id: LocalID)
```

## Discussion

Use this for entities whose identifiers are already stable across devices, such as server-assigned UUIDs or globally unique identifiers.

## Example

```swift
struct Article: AppEntity, SyncableEntity {
    var id: SyncableEntityIdentifier<UUID, UUID>

    init(id: UUID, title: String) {
        self.id = SyncableEntityIdentifier(id: id)
        self.title = title
    }
}
```
