---
title: "compositionParameterView(_:didChangeParameterWithKey:)"
path: /documentation/objectivec/nsobject-swift.class/compositionparameterview(_:didchangeparameterwithkey:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/compositionparameterview(_:didchangeparameterwithkey:)
kind: method
module: Objective-C Runtime
platforms: "macOS 10.4+ (deprecated 10.15)"
---

# compositionParameterView(_:didChangeParameterWithKey:)

*Instance Method*

Called after an input parameter in the composition parameter view has been edited.

**Availability:** macOS 10.4+ (deprecated 10.15)

```swift
func compositionParameterView(_ parameterView: QCCompositionParameterView!, didChangeParameterWithKey portKey: String!)
```

## Parameters

- `parameterView`: The composition parameter view in which the parameter changed.
- `portKey`: A key for one of the composition parameters, which is provided to you by the Quartz Composer engine.
