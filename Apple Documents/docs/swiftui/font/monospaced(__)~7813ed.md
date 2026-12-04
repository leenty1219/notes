---
title: "monospaced(_:)"
path: /documentation/swiftui/font/monospaced(_:)
url: https://developer.apple.com/documentation/swiftui/font/monospaced(_:)
kind: method
module: SwiftUI
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# monospaced(_:)

*Instance Method*

Returns a font adding or removing fixed-width design from the same family as the base font.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
func monospaced(_ isActive: Bool) -> Font
```

## Return Value

A font with the fixed-width design added or removed, from the same family as the base font, if one is available, and a default font otherwise.

## Discussion

If there’s no suitable font face in the same family, SwiftUI returns a default font.

The following example adds the `monospaced()` modifier to the default system font, then applies this font to a [`Text`](../text.md) view:

```swift
struct ContentView: View {
    let myFont = Font
        .system(size: 24)
        .monospaced(true)

    var body: some View {
        Text("Hello, world!")
            .font(myFont)
            .padding()
            .navigationTitle("Monospaced")
    }
}
```

![A macOS window showing the text Hello, world in a 24-point](https://developer.apple.com/images/com.apple.SwiftUI/Environment-Font-monospaced-1@2x.png)

SwiftUI may provide different fixed-width replacements for standard user interface fonts (such as [`title`](title.md), or a system font created with [`system(_:design:)`](system(__design_)~9c4423.md)) than for those same fonts when created by name with [`custom(_:size:)`](custom(__size_)~bad5e5.md).

The [`font(_:)`](../view/font(__)~d141ae.md) modifier applies the font to all text within the view. To mix fixed-width text with other styles in the same `Text` view, use the [`init(_:)`](../text/init(__)-1a4oh~7ad49e.md) initializer to use an appropriately-styled [`AttributedString`](../../foundation/attributedstring.md) for the text view’s content. You can use the [`init(markdown:options:baseURL:)`](../../foundation/attributedstring/init(markdown_options_baseurl_)-52n3u~89b4a7.md) initializer to provide a Markdown-formatted string containing the backtick-syntax (`…`) to apply code voice to specific ranges of the attributed string.
