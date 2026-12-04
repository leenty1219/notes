---
title: "link"
path: /documentation/foundation/nsattributedstring/key/link
url: https://developer.apple.com/documentation/foundation/nsattributedstring/key/link
kind: property
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# link

*Type Property*

The link for the text.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static let link: NSAttributedString.Key
```

## Discussion

The value of this attribute is an [`NSURL`](../../nsurl.md) object (preferred) or an [`NSString`](../../nsstring.md) object. The default value of this property is `nil`, indicating no link.

## See Also

### Getting text attribute keys

- [`cursor`](cursor.md) — The cursor object.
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
- [`toolTip`](tooltip.md) — The tooltip text.
