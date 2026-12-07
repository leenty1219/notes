---
title: "loadPlugIn:allowNonExecutable:"
path: /documentation/coreimage/ciplugin/loadplugin:allownonexecutable:
url: https://developer.apple.com/documentation/coreimage/ciplugin/loadplugin:allownonexecutable:
kind: method
module: Core Image
platforms: "macOS 10.4+ (deprecated 10.7)"
---

# loadPlugIn:allowNonExecutable:

*Type Method*

Loads filters from an image unit that have the appropriate executable status.

**Availability:** macOS 10.4+ (deprecated 10.7)

```occ
+ (void) loadPlugIn:(NSURL *) url allowNonExecutable:(BOOL) allowNonExecutable;
```

## Parameters

- `url`: The location of the image unit to load.
- `allowNonExecutable`: `TRUE` to load only those filters that are marked by the image unit as non-executable filters.

## Discussion

You need to call this method only once to load a specific image unit. The behavior of this method is not defined for multiple calls for the same image unit.

## See Also

### Deprecated

- [`loadAllPlugIns()`](loadallplugins().md) — Scans directories for files that have the `.plugin` extension and then loads the image units. *(deprecated)*
- [`load(_:allowExecutableCode:)`](load(__allowexecutablecode_)~132db1.md) — Loads filters from an image unit that have the appropriate executable status. *(deprecated)*
