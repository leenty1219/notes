---
title: "standard"
path: /documentation/swiftui/dialogseverity/standard
url: https://developer.apple.com/documentation/swiftui/dialogseverity/standard
kind: property
module: SwiftUI
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# standard

*Type Property*

A severity that indicates the dialog is being displayed for the purpose of presenting information to the user.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
static let standard: DialogSeverity
```

## See Also

### Getting severities

- [`automatic`](automatic.md) — The default dialog severity. Alerts that present an error will use `.critical` and all others will use `.standard`.
- [`critical`](critical.md) — A severity that indicates extra attention should be given to the dialog, for example when unexpected data loss may occur as a result of the action taken.
