---
title: "richTextSource"
path: /documentation/foundation/nsapplescript/richtextsource
url: https://developer.apple.com/documentation/foundation/nsapplescript/richtextsource
kind: property
module: Foundation
platforms: "macOS 10.0+"
---

# richTextSource

*Instance Property*

Returns the syntax-highlighted source code of the receiver if the receiver has been compiled and its source code is available.

**Availability:** macOS 10.0+

```swift
var richTextSource: NSAttributedString? { get }
```

## Discussion

Returns `nil` otherwise. It is possible for an instance of `NSAppleScript` that has been instantiated with [`init(contentsOf:error:)`](init(contentsof_error_)~0232a1.md) to be a script for which the source code is not available, but is nonetheless executable.
