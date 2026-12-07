---
title: "toolTip"
path: /documentation/foundation/nsattributedstring/key/tooltip
url: https://developer.apple.com/documentation/foundation/nsattributedstring/key/tooltip
kind: property
module: Foundation
platforms: "macOS 10.0+"
---

# toolTip

*Type Property*

The tooltip text.

**Availability:** macOS 10.0+

```swift
static let toolTip: NSAttributedString.Key
```

## Discussion

The value of this attribute is an [`NSString`](../../nsstring.md) object containing the tooltip text. The default value is `nil`, indicating no tooltip is available.

## See Also

### Getting text attribute keys

- [`cursor`](cursor.md) — The cursor object.
- [`link`](link.md) — The link for the text.
- [`markedClauseSegment`](markedclausesegment.md) — The index of the marked clause segment.
- [`replacementIndex`](replacementindex.md) — The replacement position associated with a format string specifier.
- [`shadow`](shadow.md) — The shadow of the text.
- [`spellingState`](spellingstate.md) — The spelling state of the text.
- [`suggestionHighlight`](suggestionhighlight.md) — A highlight associated with a Spotlight suggestion.
- [`textAlternatives`](textalternatives.md) — The alternatives for the text.
- [`textEffect`](texteffect.md) — An attribute that applies a text effect to the text.
- [`textHighlightColorScheme`](texthighlightcolorscheme.md) — The custom highlight color to apply to the text.
- [`textHighlightStyle`](texthighlightstyle.md) — An attribute that adds a highlight color to the text to emphasize it.
- [`textItemTag`](textitemtag.md) — The name of a custom tag associated with a text item.
