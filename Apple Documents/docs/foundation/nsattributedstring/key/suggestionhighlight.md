---
title: "suggestionHighlight"
path: /documentation/foundation/nsattributedstring/key/suggestionhighlight
url: https://developer.apple.com/documentation/foundation/nsattributedstring/key/suggestionhighlight
kind: property
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+"
---

# suggestionHighlight

*Type Property*

A highlight associated with a Spotlight suggestion.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+

```swift
static let suggestionHighlight: NSAttributedString.Key
```

## Discussion

The value of this attribute is an [`NSString`](../../nsstring.md) object with the text that Spotlight suggested.

## See Also

### Getting text attribute keys

- [`cursor`](cursor.md) — The cursor object.
- [`link`](link.md) — The link for the text.
- [`markedClauseSegment`](markedclausesegment.md) — The index of the marked clause segment.
- [`replacementIndex`](replacementindex.md) — The replacement position associated with a format string specifier.
- [`shadow`](shadow.md) — The shadow of the text.
- [`spellingState`](spellingstate.md) — The spelling state of the text.
- [`textAlternatives`](textalternatives.md) — The alternatives for the text.
- [`textEffect`](texteffect.md) — An attribute that applies a text effect to the text.
- [`textHighlightColorScheme`](texthighlightcolorscheme.md) — The custom highlight color to apply to the text.
- [`textHighlightStyle`](texthighlightstyle.md) — An attribute that adds a highlight color to the text to emphasize it.
- [`textItemTag`](textitemtag.md) — The name of a custom tag associated with a text item.
- [`toolTip`](tooltip.md) — The tooltip text.
