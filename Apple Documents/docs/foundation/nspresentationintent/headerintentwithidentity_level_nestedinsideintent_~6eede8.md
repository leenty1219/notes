---
title: "headerIntentWithIdentity:level:nestedInsideIntent:"
path: /documentation/foundation/nspresentationintent/headerintentwithidentity:level:nestedinsideintent:
url: https://developer.apple.com/documentation/foundation/nspresentationintent/headerintentwithidentity:level:nestedinsideintent:
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# headerIntentWithIdentity:level:nestedInsideIntent:

*Type Method*

Creates a header intent with the provided information.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```occ
+ (NSPresentationIntent *) headerIntentWithIdentity:(NSInteger) identity level:(NSInteger) level nestedInsideIntent:(NSPresentationIntent *) parent;
```

## Parameters

- `identity`: The unique identifier for the intent.
- `level`: The level for the header section. Specify `1` or greater for this parameter. Don’t specify `0`.
- `parent`: The parent intent of the header.

## Return Value

A new intent with the kind set to [`NSPresentationIntentKindHeader`](../nspresentationintentkind/nspresentationintentkindheader.md).

## See Also

### Creating a presentation intent

- [`paragraphIntentWithIdentity:nestedInsideIntent:`](paragraphintentwithidentity_nestedinsideintent_~2eb478.md) — Creates a  paragraph intent with the provided information.
- [`orderedListIntentWithIdentity:nestedInsideIntent:`](orderedlistintentwithidentity_nestedinsideintent_~c4f99a.md) — Creates an ordered-list intent with the provided information.
- [`unorderedListIntentWithIdentity:nestedInsideIntent:`](unorderedlistintentwithidentity_nestedinsideintent_~0c3b16.md) — Creates an unordered-list intent with the provided information.
- [`listItemIntentWithIdentity:ordinal:nestedInsideIntent:`](listitemintentwithidentity_ordinal_nestedinsideintent_~fd0e5a.md) — Creates an item for an ordered list with the provided information.
- [`codeBlockIntentWithIdentity:languageHint:nestedInsideIntent:`](codeblockintentwithidentity_languagehint_nestedinsideintent_~388335.md) — Creates an code-block intent with the provided information.
- [`blockQuoteIntentWithIdentity:nestedInsideIntent:`](blockquoteintentwithidentity_nestedinsideintent_~cf7a0f.md) — Creates a block-quote intent with the provided information.
- [`thematicBreakIntentWithIdentity:nestedInsideIntent:`](thematicbreakintentwithidentity_nestedinsideintent_~d8bceb.md) — Creates a thematic break intent with the provided information.
- [`tableIntentWithIdentity:columnCount:alignments:nestedInsideIntent:`](tableintentwithidentity_columncount_alignments_nestedinsideintent_~7c54b5.md) — Creates a table intent with the provided information.
- [`tableHeaderRowIntentWithIdentity:nestedInsideIntent:`](tableheaderrowintentwithidentity_nestedinsideintent_~f09caf.md) — Creates a table header intent with the provided information.
- [`tableRowIntentWithIdentity:row:nestedInsideIntent:`](tablerowintentwithidentity_row_nestedinsideintent_~795c9c.md) — Creates a table row intent with the provided information.
- [`tableCellIntentWithIdentity:column:nestedInsideIntent:`](tablecellintentwithidentity_column_nestedinsideintent_~32b422.md) — Creates a table cell intent with the provided information.
