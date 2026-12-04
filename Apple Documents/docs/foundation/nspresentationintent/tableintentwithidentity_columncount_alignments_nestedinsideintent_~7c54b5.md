---
title: "tableIntentWithIdentity:columnCount:alignments:nestedInsideIntent:"
path: /documentation/foundation/nspresentationintent/tableintentwithidentity:columncount:alignments:nestedinsideintent:
url: https://developer.apple.com/documentation/foundation/nspresentationintent/tableintentwithidentity:columncount:alignments:nestedinsideintent:
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# tableIntentWithIdentity:columnCount:alignments:nestedInsideIntent:

*Type Method*

Creates a table intent with the provided information.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```occ
+ (NSPresentationIntent *) tableIntentWithIdentity:(NSInteger) identity columnCount:(NSInteger) columnCount alignments:(NSArray<NSNumber *> *) alignments nestedInsideIntent:(NSPresentationIntent *) parent;
```

## Parameters

- `identity`: The unique identifier for the intent.
- `columnCount`: The number of columns in the table.
- `alignments`: The text alignments for each column. For each `NSNumber` in the array, set the value to a value from the [`NSPresentationIntentTableColumnAlignment`](../nspresentationintenttablecolumnalignment.md) enumerated type.
- `parent`: The parent intent of the table.

## Return Value

A new intent with the kind set to [`NSPresentationIntentKindTable`](../nspresentationintentkind/nspresentationintentkindtable.md).

## See Also

### Creating a presentation intent

- [`paragraphIntentWithIdentity:nestedInsideIntent:`](paragraphintentwithidentity_nestedinsideintent_~2eb478.md) — Creates a  paragraph intent with the provided information.
- [`headerIntentWithIdentity:level:nestedInsideIntent:`](headerintentwithidentity_level_nestedinsideintent_~6eede8.md) — Creates a header intent with the provided information.
- [`orderedListIntentWithIdentity:nestedInsideIntent:`](orderedlistintentwithidentity_nestedinsideintent_~c4f99a.md) — Creates an ordered-list intent with the provided information.
- [`unorderedListIntentWithIdentity:nestedInsideIntent:`](unorderedlistintentwithidentity_nestedinsideintent_~0c3b16.md) — Creates an unordered-list intent with the provided information.
- [`listItemIntentWithIdentity:ordinal:nestedInsideIntent:`](listitemintentwithidentity_ordinal_nestedinsideintent_~fd0e5a.md) — Creates an item for an ordered list with the provided information.
- [`codeBlockIntentWithIdentity:languageHint:nestedInsideIntent:`](codeblockintentwithidentity_languagehint_nestedinsideintent_~388335.md) — Creates an code-block intent with the provided information.
- [`blockQuoteIntentWithIdentity:nestedInsideIntent:`](blockquoteintentwithidentity_nestedinsideintent_~cf7a0f.md) — Creates a block-quote intent with the provided information.
- [`thematicBreakIntentWithIdentity:nestedInsideIntent:`](thematicbreakintentwithidentity_nestedinsideintent_~d8bceb.md) — Creates a thematic break intent with the provided information.
- [`tableHeaderRowIntentWithIdentity:nestedInsideIntent:`](tableheaderrowintentwithidentity_nestedinsideintent_~f09caf.md) — Creates a table header intent with the provided information.
- [`tableRowIntentWithIdentity:row:nestedInsideIntent:`](tablerowintentwithidentity_row_nestedinsideintent_~795c9c.md) — Creates a table row intent with the provided information.
- [`tableCellIntentWithIdentity:column:nestedInsideIntent:`](tablecellintentwithidentity_column_nestedinsideintent_~32b422.md) — Creates a table cell intent with the provided information.
