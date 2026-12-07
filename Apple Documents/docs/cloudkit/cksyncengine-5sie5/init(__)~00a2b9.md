---
title: "init(_:)"
path: /documentation/cloudkit/cksyncengine-5sie5/init(_:)
url: https://developer.apple.com/documentation/cloudkit/cksyncengine-5sie5/init(_:)
kind: init
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# init(_:)

*Initializer*

Creates a sync engine with the specified configuration.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
init(_ configuration: CKSyncEngine.Configuration)
```

## Parameters

- `configuration`: The attributes of the new sync engine, such as the associated database and the object to use as the engine’s delegate. For more information, see [`CKSyncEngine.Configuration`](configuration.md).

## See Also

### Creating a sync engine

- [`CKSyncEngine.Configuration`](configuration.md) — A type that configures the attributes and behavior of a sync engine.
