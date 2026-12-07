---
title: "monospaced()"
path: /documentation/swiftui/font/monospaced()
url: https://developer.apple.com/documentation/swiftui/font/monospaced()
kind: method
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# monospaced()

*Instance Method*

Returns a fixed-width font from the same family as the base font.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
func monospaced() -> Font
```

## Return Value

A fixed-width font from the same family as the base font, if one is available, and a default fixed-width font otherwise.

## Discussion

If there’s no suitable font face in the same family, SwiftUI returns a default fixed-width font.

The following example adds the `monospaced()` modifier to the default system font, then applies this font to a [`Text`](../text.md) view:

```swift
struct ContentView: View {
    let myFont = Font
        .system(size: 24)
        .monospaced()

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

The [`font(_:)`](../view/font(__)~d141ae.md) modifier applies the font to all text within the view. To mix fixed-width text with other styles in the same `Text` view, use the [`init(_:)`](../text/init(__)-1a4oh~7ad49e.md) initializer to use an appropropriately-styled [`AttributedString`](../../foundation/attributedstring.md) for the text view’s content. You can use the [`init(markdown:options:baseURL:)`](../../foundation/attributedstring/init(markdown_options_baseurl_)-52n3u~89b4a7.md) initializer to provide a Markdown-formatted string containing the backtick-syntax (`…`) to apply code voice to specific ranges of the attributed string.

## See Also

### Styling a font

- [`bold()`](bold().md) — Adds bold or emphasized styling to the font.
- [`italic()`](italic().md) — Adds italics to the font.
- [`monospacedDigit()`](monospaceddigit().md) — Returns a modified font that uses fixed-width digits, while leaving other characters proportionally spaced.
- [`smallCaps()`](smallcaps().md) — Adjusts the font to enable all small capitals.
- [`lowercaseSmallCaps()`](lowercasesmallcaps().md) — Adjusts the font to enable lowercase small capitals.
- [`uppercaseSmallCaps()`](uppercasesmallcaps().md) — Adjusts the font to enable uppercase small capitals.
- [`weight(_:)`](weight(__)~3113ff.md) — Sets the weight of the font.
- [`width(_:)`](width(__)~56c989.md) — Sets the width of the font.
- [`Font.Width`](width.md) — A width to use for fonts that have multiple widths.
- [`leading(_:)`](leading(__)~32fc7a.md) — Adjusts the line spacing of a font.
- [`Font.Leading`](leading.md) — A line spacing adjustment that you can apply to a font.
