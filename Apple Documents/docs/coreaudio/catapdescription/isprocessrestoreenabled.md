---
title: "isProcessRestoreEnabled"
path: /documentation/coreaudio/catapdescription/isprocessrestoreenabled
url: https://developer.apple.com/documentation/coreaudio/catapdescription/isprocessrestoreenabled
kind: property
module: Core Audio
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 26.0+, macOS 26.0+"
---

# isProcessRestoreEnabled

*Instance Property*

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 26.0+, macOS 26.0+

```swift
var isProcessRestoreEnabled: Bool { get set }
```

## Discussion

True if this tap should save tapped processes by bundle ID when they exit, and restore them to the tap when they start up again.
