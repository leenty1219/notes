---
title: "registerGroupActivity(_:)"
path: /documentation/foundation/nsitemprovider/registergroupactivity(_:)
url: https://developer.apple.com/documentation/foundation/nsitemprovider/registergroupactivity(_:)
kind: method
module: Foundation
platforms: "iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS 1.0+"
---

# registerGroupActivity(_:)

*Instance Method*

Registers a group activity instance with the specificed options.

**Availability:** iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS 1.0+

```swift
@nonobjc func registerGroupActivity<ActivityType>(_ activity: ActivityType) where ActivityType : GroupActivity
```

## Parameters

- `activity`: The `GroupActivity` to register.

## See Also

### Registering group activities

- [`registerGroupActivity(preparationHandler:)`](registergroupactivity(preparationhandler_)~7d70d9.md) — Registers a group activity instance asynchronously with the specified options.
