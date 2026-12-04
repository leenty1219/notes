---
title: "eraseProgressPanel(_:eraseDidFinish:)"
path: /documentation/objectivec/nsobject-swift.class/eraseprogresspanel(_:erasedidfinish:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/eraseprogresspanel(_:erasedidfinish:)
kind: method
module: Objective-C Runtime
platforms: "macOS"
---

# eraseProgressPanel(_:eraseDidFinish:)

*Instance Method*

Notification sent by the panel before display.

**Availability:** macOS

```swift
func eraseProgressPanel(_ theErasePanel: DREraseProgressPanel!, eraseDidFinish erase: DRErase!) -> Bool
```

## Parameters

- `theErasePanel`: The progress panel
- `erase`: The object that performed the erase.

## Discussion

This method allows the delegate to handle or modify the end-of-burn feedback performed by the progress panel. Return `YES` to indicate the delegate handled the burn completion and the standard feedback should be supressed. If this method returns `NO`, the normal end-of-burn handling is performed (displaying an error if appropriate, playing an “I’m done” sound, etc).

The delegate is messaged before the progress panel is ordered out so a sheet may be displayed on a progress panel displayed as a window.
