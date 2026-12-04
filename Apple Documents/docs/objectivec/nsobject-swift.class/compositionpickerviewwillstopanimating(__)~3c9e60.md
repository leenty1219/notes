---
title: "compositionPickerViewWillStopAnimating(_:)"
path: /documentation/objectivec/nsobject-swift.class/compositionpickerviewwillstopanimating(_:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/compositionpickerviewwillstopanimating(_:)
kind: method
module: Objective-C Runtime
platforms: "macOS 10.4+ (deprecated 10.15)"
---

# compositionPickerViewWillStopAnimating(_:)

*Instance Method*

Performs custom tasks when the composition picker view stops animating a composition.

**Availability:** macOS 10.4+ (deprecated 10.15)

```swift
func compositionPickerViewWillStopAnimating(_ pickerView: QCCompositionPickerView!)
```

## Parameters

- `pickerView`: The composition picker view in which the composition stopped animating.

## Discussion

Quartz Composer invokes  this method whenever the composition picker view stops animating a composition. Implement this method if you want to perform custom tasks at that time.
