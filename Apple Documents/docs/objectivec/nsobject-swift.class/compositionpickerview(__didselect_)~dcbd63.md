---
title: "compositionPickerView(_:didSelect:)"
path: /documentation/objectivec/nsobject-swift.class/compositionpickerview(_:didselect:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/compositionpickerview(_:didselect:)
kind: method
module: Objective-C Runtime
platforms: "macOS 10.4+ (deprecated 10.15)"
---

# compositionPickerView(_:didSelect:)

*Instance Method*

Performs custom tasks when the selected composition in the composition picker view changes.

**Availability:** macOS 10.4+ (deprecated 10.15)

```swift
func compositionPickerView(_ pickerView: QCCompositionPickerView!, didSelect composition: QCComposition!)
```

## Parameters

- `pickerView`: The composition picker view in which the selection changed.
- `composition`: The selected composition or `nil` if the previously selected composition is no longer selected.

## Discussion

Quartz Composer invokes this method when the selected composition in the composition picker view changes. Implement this method if you want to perform custom tasks at that time.
