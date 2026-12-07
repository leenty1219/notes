---
title: "accessibilityHidden(_:)"
path: /documentation/charts/vectorizedchartcontent/accessibilityhidden(_:)
url: https://developer.apple.com/documentation/charts/vectorizedchartcontent/accessibilityhidden(_:)
kind: method
module: Swift Charts
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# accessibilityHidden(_:)

*Instance Method*

Specifies whether to hide this chart content from system accessibility features.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
nonisolated func accessibilityHidden(_ hidden: KeyPath<Self.DataElement, Bool>) -> some VectorizedChartContent<Self.DataElement>

```

## See Also

### Configuring accessibility

- [`accessibilityIdentifier(_:)`](accessibilityidentifier(__)~8d7696.md) — Adds an identifier string to the chart content.
- [`accessibilityLabel(_:)`](accessibilitylabel(__)-5r0pw~ab4ba4.md) — Adds a label to the chart content that describes its contents.
- [`accessibilityLabel(_:)`](accessibilitylabel(__)-8zoay~29979d.md) — Adds a label to the chart content that describes its contents.
- [`accessibilityLabel(_:)`](accessibilitylabel(__)-46jbt~98dc89.md) — Adds a label to the chart content that describes its contents.
- [`accessibilityValue(_:)`](accessibilityvalue(__)-2rv8b~aafaad.md) — Adds a description of the value that the chart content contains.
- [`accessibilityValue(_:)`](accessibilityvalue(__)-pylk~e4a5e7.md) — Adds a description of the value that the chart content contains.
- [`accessibilityValue(_:)`](accessibilityvalue(__)-3dei8~6a4589.md) — Adds a description of the value that the chart content contains.
