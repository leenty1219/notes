---
title: "compositionPickerViewDidStartAnimating(_:)"
path: /documentation/objectivec/nsobject-swift.class/compositionpickerviewdidstartanimating(_:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/compositionpickerviewdidstartanimating(_:)
kind: method
module: Objective-C Runtime
platforms: "macOS 10.4+ (deprecated 10.15)"
---

# compositionPickerViewDidStartAnimating(_:)

*Instance Method*

Performs custom tasks when the composition picker view starts animating a composition.

**Availability:** macOS 10.4+ (deprecated 10.15)

```swift
func compositionPickerViewDidStartAnimating(_ pickerView: QCCompositionPickerView!)
```

## Parameters

- `pickerView`: The composition picker view in which the composition started animating.

## Discussion

Quartz Composer invokes  this method when  the composition picker view starts animating a composition. Implement this method if you want to perform custom tasks at that time.
