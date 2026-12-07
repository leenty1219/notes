---
title: "textItemTag"
path: /documentation/foundation/nsattributedstring/key/textitemtag
url: https://developer.apple.com/documentation/foundation/nsattributedstring/key/textitemtag
kind: property
module: Foundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, visionOS 1.0+"
---

# textItemTag

*Type Property*

The name of a custom tag associated with a text item.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, visionOS 1.0+

```swift
static let textItemTag: NSAttributedString.Key
```

## Discussion

The value of this attribute is an [`NSString`](../../nsstring.md) object with the tag name of a [`UITextItem`](../../../uikit/uitextitem.md) object.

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
- [`toolTip`](tooltip.md) — The tooltip text.
