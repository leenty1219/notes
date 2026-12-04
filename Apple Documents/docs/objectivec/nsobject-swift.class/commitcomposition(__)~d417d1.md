---
title: "commitComposition(_:)"
path: /documentation/objectivec/nsobject-swift.class/commitcomposition(_:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/commitcomposition(_:)
kind: method
module: Objective-C Runtime
platforms: "macOS"
---

# commitComposition(_:)

*Instance Method*

Informs the controller that the composition should be committed.

**Availability:** macOS

```swift
func commitComposition(_ sender: Any!)
```

## Parameters

- `sender`: The client object requesting the input method to commit the composition.

## Discussion

If an input method implements this method, it is called when the client wants to end the composition session immediately. A typical response would be to call the `insertText` method of the client and then clean up any per-session buffers and variables. After receiving this message an input method should consider the given composition session finished.
