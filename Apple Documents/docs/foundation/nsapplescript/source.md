---
title: "source"
path: /documentation/foundation/nsapplescript/source
url: https://developer.apple.com/documentation/foundation/nsapplescript/source
kind: property
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# source

*Instance Property*

The script source for the receiver.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var source: String? { get }
```

## Discussion

It is possible for an `NSAppleScript` that has been instantiated with [`init(contentsOf:error:)`](init(contentsof_error_)~0232a1.md) to be a script for which the source code is not available but is nonetheless executable.

## See Also

### Getting Information About a Script

- [`isCompiled`](iscompiled.md) — A Boolean value that indicates whether the receiver’s script has been compiled.
