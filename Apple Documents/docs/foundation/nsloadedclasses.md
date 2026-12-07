---
title: "NSLoadedClasses"
path: /documentation/foundation/nsloadedclasses
url: https://developer.apple.com/documentation/foundation/nsloadedclasses
kind: var
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSLoadedClasses

*Global Variable*

A constant used as a key for the `userInfo` dictionary of a [`didLoadNotification`](bundle/didloadnotification.md) notification that corresponds to an array of names of each class that was loaded.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let NSLoadedClasses: String
```

## See Also

### Getting classes from a bundle

- [`classNamed(_:)`](bundle/classnamed(__)~370108.md) — Returns the `Class` object for the specified name.
- [`principalClass`](bundle/principalclass.md) — The bundle’s principal class.
- [`didLoadNotification`](bundle/didloadnotification.md) — A notification that lets observers know when classes are dynamically loaded.
- [`Bundle.DidLoadMessage`](bundle/didloadmessage.md) — A message a bundle sends when it dynamically loads a class.
