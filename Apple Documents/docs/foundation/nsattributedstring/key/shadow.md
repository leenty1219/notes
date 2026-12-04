---
title: "shadow"
path: /documentation/foundation/nsattributedstring/key/shadow
url: https://developer.apple.com/documentation/foundation/nsattributedstring/key/shadow
kind: property
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# shadow

*Type Property*

The shadow of the text.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static let shadow: NSAttributedString.Key
```

## Discussion

The value of this attribute is an [`NSShadow`](../../../appkit/nsshadow.md) object. The default value of this property is `nil`.

## See Also

### Getting text attribute keys

- [`cursor`](cursor.md) — The cursor object.
- [`link`](link.md) — The link for the text.
- [`markedClauseSegment`](markedclausesegment.md) — The index of the marked clause segment.
- [`replacementIndex`](replacementindex.md) — The replacement position associated with a format string specifier.
- [`spellingState`](spellingstate.md) — The spelling state of the text.
- [`suggestionHighlight`](suggestionhighlight.md) — A highlight associated with a Spotlight suggestion.
- [`textAlternatives`](textalternatives.md) — The alternatives for the text.
- [`textEffect`](texteffect.md) — An attribute that applies a text effect to the text.
- [`textHighlightColorScheme`](texthighlightcolorscheme.md) — The custom highlight color to apply to the text.
- [`textHighlightStyle`](texthighlightstyle.md) — An attribute that adds a highlight color to the text to emphasize it.
- [`textItemTag`](textitemtag.md) — The name of a custom tag associated with a text item.
- [`toolTip`](tooltip.md) — The tooltip text.
