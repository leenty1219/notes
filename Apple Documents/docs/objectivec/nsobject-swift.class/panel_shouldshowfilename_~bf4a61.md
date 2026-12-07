---
title: "panel:shouldShowFilename:"
path: /documentation/objectivec/nsobject-swift.class/panel:shouldshowfilename:
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/panel:shouldshowfilename:
kind: method
module: Objective-C Runtime
platforms: "macOS 10.0+ (deprecated 10.6)"
---

# panel:shouldShowFilename:

*Instance Method*

Gives the delegate the opportunity to filter items that it doesn’t want the user to choose.

**Availability:** macOS 10.0+ (deprecated 10.6)

```occ
- (BOOL) panel:(id) sender shouldShowFilename:(NSString *) filename;
```

## Parameters

- `sender`: Panel that is querying whether it should show a certain file.
- `filename`: String representing the name of the file to be loaded in the browser.

## Return Value

[`YES`](../yes.md) if `filename` should be selectable, and [`NO`](../no.md) if the save panel should disable the file or directory.

## Discussion

The `NSSavePanel` object `sender` sends this message to the panel’s delegate for each file or directory (filename) it is about to load in the browser.

## See Also

### Related Documentation

- [`panel(_:shouldEnable:)`](../../appkit/nsopensavepaneldelegate/panel(__shouldenable_)~42362d.md) — Asks the delegate whether the specified URL should be enabled in the Open panel.
