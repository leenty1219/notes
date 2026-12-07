---
title: "init(_:)"
path: /documentation/foundation/nssortdescriptor/init(_:)-527yl
url: https://developer.apple.com/documentation/foundation/nssortdescriptor/init(_:)-527yl
kind: init
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# init(_:)

*Initializer*

Creates an `NSSortDescriptor` representing the same sort as the given `SortDescriptor`.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
@backDeployed(before: iOS 17, macOS 14, tvOS 17, watchOS 10)
convenience init<Compared>(_ sortDescriptor: SortDescriptor<Compared>) where Compared : NSObject
```

## Parameters

- `sortDescriptor`: The `SortDescriptor` to convert.
