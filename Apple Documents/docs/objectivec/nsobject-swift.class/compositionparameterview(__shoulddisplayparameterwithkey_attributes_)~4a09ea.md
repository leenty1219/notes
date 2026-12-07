---
title: "compositionParameterView(_:shouldDisplayParameterWithKey:attributes:)"
path: /documentation/objectivec/nsobject-swift.class/compositionparameterview(_:shoulddisplayparameterwithkey:attributes:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/compositionparameterview(_:shoulddisplayparameterwithkey:attributes:)
kind: method
module: Objective-C Runtime
platforms: "macOS 10.4+ (deprecated 10.15)"
---

# compositionParameterView(_:shouldDisplayParameterWithKey:attributes:)

*Instance Method*

Allows you to define which composition parameters are visible in the user interface when the composition parameter view refreshes.

**Availability:** macOS 10.4+ (deprecated 10.15)

```swift
func compositionParameterView(_ parameterView: QCCompositionParameterView!, shouldDisplayParameterWithKey portKey: String!, attributes portAttributes: [AnyHashable : Any]! = [:]) -> Bool
```

## Parameters

- `parameterView`: The composition parameter view in which the selection changed.
- `portKey`: A key for one of the composition parameters, which is provided to you by the Quartz Composer engine.
- `portAttributes`: A dictionary of the attributes that you want to display in the user interface.

## Return Value

Return[`YES`](../yes.md) if the port attributes should be displayed; [`NO`](../no.md) otherwise.
