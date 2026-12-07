---
title: "init()"
path: /documentation/foundation/operatingsystemversion/init()
url: https://developer.apple.com/documentation/foundation/operatingsystemversion/init()
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init()

*Initializer*

Creates an empty operating system version.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init()
```

## Discussion

After initialization, the [`majorVersion`](majorversion.md), [`minorVersion`](minorversion.md), and [`patchVersion`](patchversion.md) are all `0`.

## See Also

### Creating an Operating System Version

- [`init(majorVersion:minorVersion:patchVersion:)`](init(majorversion_minorversion_patchversion_)~7c8958.md) — Creates an operating system version with the provided values.
