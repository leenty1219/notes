---
title: "symbolRenderingMode"
path: /documentation/swiftui/environmentvalues/symbolrenderingmode
url: https://developer.apple.com/documentation/swiftui/environmentvalues/symbolrenderingmode
kind: property
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# symbolRenderingMode

*Instance Property*

The current symbol rendering mode, or `nil` denoting that the mode is picked automatically using the current image and foreground style as parameters.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
var symbolRenderingMode: SymbolRenderingMode? { get set }
```

## See Also

### Setting symbol rendering modes

- [`symbolRenderingMode(_:)`](../view/symbolrenderingmode(__)~d41616.md) — Sets the rendering mode for symbol images within this view.
- [`SymbolRenderingMode`](../symbolrenderingmode.md) — A symbol rendering mode.
- [`SymbolColorRenderingMode`](../symbolcolorrenderingmode.md) — A method of filling a layer in a symbol image.
- [`SymbolVariableValueMode`](../symbolvariablevaluemode.md) — A method of rendering the variable value of a symbol image.
