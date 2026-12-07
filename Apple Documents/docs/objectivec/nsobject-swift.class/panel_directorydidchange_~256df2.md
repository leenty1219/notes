---
title: "panel:directoryDidChange:"
path: /documentation/objectivec/nsobject-swift.class/panel:directorydidchange:
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/panel:directorydidchange:
kind: method
module: Objective-C Runtime
platforms: "macOS 10.3+ (deprecated 10.6)"
---

# panel:directoryDidChange:

*Instance Method*

Tells the delegate that the user has changed the selected directory in the `NSSavePanel` object specified.

**Availability:** macOS 10.3+ (deprecated 10.6)

```occ
- (void) panel:(id) sender directoryDidChange:(NSString *) path;
```

## Parameters

- `sender`: Panel whose directory has changed.
- `path`: String representing the new directory’s path.

## See Also

### Related Documentation

- [`panel(_:didChangeToDirectoryURL:)`](../../appkit/nsopensavepaneldelegate/panel(__didchangetodirectoryurl_)~9d7ff6.md) — Tells the delegate that the user changed the selected directory to the directory located at the specified URL.
