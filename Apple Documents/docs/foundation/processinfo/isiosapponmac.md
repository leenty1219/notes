---
title: "isiOSAppOnMac"
path: /documentation/foundation/processinfo/isiosapponmac
url: https://developer.apple.com/documentation/foundation/processinfo/isiosapponmac
kind: property
module: Foundation
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+"
---

# isiOSAppOnMac

*Instance Property*

A Boolean value that indicates whether the process is an iPhone or iPad app running on a Mac.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+

```swift
var isiOSAppOnMac: Bool { get }
```

## Discussion

The value of this property is [`true`](../../swift/true.md) only when the process is an iOS app running on a Mac. The value of the property is [`false`](../../swift/false.md) for all other apps on the Mac, including Mac apps built using Mac Catalyst. The property is also [`false`](../../swift/false.md) for processes running on platforms other than macOS.

## See Also

### Accessing process information

- [`arguments`](arguments.md) — Array of strings with the command-line arguments for the process.
- [`environment`](environment.md) — The variable names (keys) and their values in the environment from which the process was launched.
- [`globallyUniqueString`](globallyuniquestring.md) — Global unique identifier for the process.
- [`isMacCatalystApp`](ismaccatalystapp.md) — A Boolean value that indicates whether the process originated as an iOS app and runs on macOS.
- [`isiOSAppOnVision`](isiosapponvision.md) — A Boolean value that indicates whether the process is an iPhone or iPad app running on visionOS.
- [`processIdentifier`](processidentifier.md) — The identifier of the process (often called process ID).
- [`processName`](processname.md) — The name of the process.
