---
title: "autoupdatingCurrent"
path: /documentation/foundation/timezone/autoupdatingcurrent
url: https://developer.apple.com/documentation/foundation/timezone/autoupdatingcurrent
kind: property
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# autoupdatingCurrent

*Type Property*

The time zone currently used by the system, automatically updating to the user’s current preference.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var autoupdatingCurrent: TimeZone { get }
```

## Discussion

If this time zone is mutated, then it no longer tracks the system time zone.

The autoupdating time zone only compares equal to itself.

## See Also

### Getting the Current Time Zone

- [`current`](current.md) — The time zone currently used by the system.
