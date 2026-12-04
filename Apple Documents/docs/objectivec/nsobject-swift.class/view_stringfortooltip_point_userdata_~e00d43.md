---
title: "view:stringForToolTip:point:userData:"
path: /documentation/objectivec/nsobject-swift.class/view:stringfortooltip:point:userdata:
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/view:stringfortooltip:point:userdata:
kind: method
module: Objective-C Runtime
platforms: "macOS 10.0+ (deprecated 11.0)"
---

# view:stringForToolTip:point:userData:

*Instance Method*

Returns the tool tip string to be displayed due to the cursor pausing at location `point` within the tool tip rectangle identified by `tag` in the view `view`.

**Availability:** macOS 10.0+ (deprecated 11.0)

```occ
- (NSString *) view:(NSView *) view stringForToolTip:(NSToolTipTag) tag point:(NSPoint) point userData:(void *) data;
```

## Discussion

`userData` is additional information provided by the creator of the tool tip rectangle.

## See Also

### Related Documentation

- [Online Help](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/OnlineHelp/OnlineHelp.html#//apple_ref/doc/uid/10000009i)
- [`addToolTip(_:owner:userData:)`](../../appkit/nsview/addtooltip(__owner_userdata_)~616bb9.md) — Creates a tooltip for a defined area in the view and returns a tag that identifies the tooltip rectangle.
