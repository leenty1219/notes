---
title: "panel:isValidFilename:"
path: /documentation/objectivec/nsobject-swift.class/panel:isvalidfilename:
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/panel:isvalidfilename:
kind: method
module: Objective-C Runtime
platforms: "macOS 10.0+ (deprecated 10.6)"
---

# panel:isValidFilename:

*Instance Method*

Gives the delegate the opportunity to validate selected items.

**Availability:** macOS 10.0+ (deprecated 10.6)

```occ
- (BOOL) panel:(id) sender isValidFilename:(NSString *) filename;
```

## Parameters

- `sender`: Panel requesting filename validation.
- `filename`: String representing the filename to validate.

## Return Value

[`YES`](../yes.md) if the filename is valid, or [`NO`](../no.md) if the save panel should stay in its modal loop and wait for the user to type in or select a different filename or names.

## Discussion

The `NSSavePanel` object `sender` sends this message just before the end of a modal session for each filename displayed or selected (including filenames in multiple selections). If the delegate refuses a filename in a multiple selection, none of the filenames in the selection is accepted.

## See Also

### Related Documentation

- [`panel(_:validate:)`](../../appkit/nsopensavepaneldelegate/panel(__validate_)~deed85.md) — Asks the delegate to validate the URL for a file that the user selected.
