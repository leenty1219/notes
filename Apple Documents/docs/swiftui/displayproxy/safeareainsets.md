---
title: "safeAreaInsets"
path: /documentation/swiftui/displayproxy/safeareainsets
url: https://developer.apple.com/documentation/swiftui/displayproxy/safeareainsets
kind: property
module: SwiftUI
platforms: "macOS 15.0+"
---

# safeAreaInsets

*Instance Property*

The safe area inset of this display.

**Availability:** macOS 15.0+

```swift
let safeAreaInsets: EdgeInsets
```

## Discussion

On macOS, the safe area contains space occupied by the dock and menu bar, and is dependent on the current user settings. Additionally, on Macs that include a camera housing in the bezel, the safe area contains the vertical space occupied by the bezel.
