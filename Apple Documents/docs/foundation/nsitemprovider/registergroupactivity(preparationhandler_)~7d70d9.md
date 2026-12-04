---
title: "registerGroupActivity(preparationHandler:)"
path: /documentation/foundation/nsitemprovider/registergroupactivity(preparationhandler:)
url: https://developer.apple.com/documentation/foundation/nsitemprovider/registergroupactivity(preparationhandler:)
kind: method
module: Foundation
platforms: "iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS 1.0+"
---

# registerGroupActivity(preparationHandler:)

*Instance Method*

Registers a group activity instance asynchronously with the specified options.

**Availability:** iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS 1.0+

```swift
@nonobjc func registerGroupActivity<ActivityType>(preparationHandler: @escaping () async throws -> ActivityType) where ActivityType : GroupActivity
```

## Parameters

- `preparationHandler`: The handler the service invokes when it registers the `GroupActivity`.

## See Also

### Registering group activities

- [`registerGroupActivity(_:)`](registergroupactivity(__)~f09565.md) — Registers a group activity instance with the specificed options.
