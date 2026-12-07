---
title: "autocorrectionDisabled"
path: /documentation/swiftui/environmentvalues/autocorrectiondisabled
url: https://developer.apple.com/documentation/swiftui/environmentvalues/autocorrectiondisabled
kind: property
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 8.0+"
---

# autocorrectionDisabled

*Instance Property*

A Boolean value that determines whether the view hierarchy has auto-correction enabled.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 8.0+

```swift
@export(implementation) var autocorrectionDisabled: Bool { get set }
```

## Discussion

The default value is `false`.

## See Also

### Managing text entry

- [`autocorrectionDisabled(_:)`](../view/autocorrectiondisabled(__)~f0bedb.md) — Sets whether to disable autocorrection for this view.
- [`keyboardType(_:)`](../view/keyboardtype(__)~993356.md) — Sets the keyboard type for this view.
- [`scrollDismissesKeyboard(_:)`](../view/scrolldismisseskeyboard(__)~b7c086.md) — Configures the behavior in which scrollable content interacts with the software keyboard.
- [`textContentType(_:)`](../view/textcontenttype(__)~3ca3d4.md) — Sets the text content type for this view, which the system uses to offer suggestions while the user enters text on macOS.
- [`textInputAutocapitalization(_:)`](../view/textinputautocapitalization(__)~5c575e.md) — Sets how often the shift key in the keyboard is automatically enabled.
- [`TextInputAutocapitalization`](../textinputautocapitalization.md) — The kind of autocapitalization behavior applied during text input.
- [`textInputBorderShape(_:)`](../view/textinputbordershape(__)~55c50c.md) — Sets the border shape for text input controls in the view hierarchy.
- [`TextInputBorderShape`](../textinputbordershape.md) — A shape used to draw the border of a text input control.
- [`textInputCompletion(_:)`](../view/textinputcompletion(__)~ba89fa.md) — Associates a fully formed string with the value of this view when used as a text input suggestion
- [`textInputSuggestions(_:)`](../view/textinputsuggestions(__)~b7d771.md) — Configures the text input suggestions for this view.
- [`textInputSuggestions(_:content:)`](../view/textinputsuggestions(__content_)~3ddbd1.md) — Configures the text input suggestions for this view.
- [`textInputSuggestions(_:id:content:)`](../view/textinputsuggestions(__id_content_)~81315f.md) — Configures the text input suggestions for this view.
- [`textContentType(_:)`](../view/textcontenttype(__)-4dqqb~5f3713.md) — Sets the text content type for this view, which the system uses to offer suggestions while the user enters text on a watchOS device.
- [`textContentType(_:)`](../view/textcontenttype(__)-6fic1~202736.md) — Sets the text content type for this view, which the system uses to offer suggestions while the user enters text on macOS.
- [`textContentType(_:)`](../view/textcontenttype(__)-ufdv~69edb3.md) — Sets the text content type for this view, which the system uses to offer suggestions while the user enters text on an iOS or tvOS device.
