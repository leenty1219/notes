---
title: "automatic"
path: /documentation/swiftui/dialogseverity/automatic
url: https://developer.apple.com/documentation/swiftui/dialogseverity/automatic
kind: property
module: SwiftUI
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 13.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# automatic

*Type Property*

The default dialog severity. Alerts that present an error will use `.critical` and all others will use `.standard`.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 13.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
static let automatic: DialogSeverity
```

## See Also

### Getting severities

- [`standard`](standard.md) — A severity that indicates the dialog is being displayed for the purpose of presenting information to the user.
- [`critical`](critical.md) — A severity that indicates extra attention should be given to the dialog, for example when unexpected data loss may occur as a result of the action taken.
