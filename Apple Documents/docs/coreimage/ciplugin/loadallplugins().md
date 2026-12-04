---
title: "loadAllPlugIns()"
path: /documentation/coreimage/ciplugin/loadallplugins()
url: https://developer.apple.com/documentation/coreimage/ciplugin/loadallplugins()
kind: method
module: Core Image
platforms: "macOS 10.4+ (deprecated 10.15)"
---

# loadAllPlugIns()

*Type Method*

Scans directories for files that have the `.plugin` extension and then loads the image units.

**Availability:** macOS 10.4+ (deprecated 10.15)

```swift
class func loadAllPlugIns()
```

## Discussion

This method scans the following directories:

- `/Library/Graphics/Image Units`
- ~`/Library/Graphics/Image Units`

Call this method once. If you call this method more than once, Core Image loads newly added image units, but image units (and the filters they contain) that are already loaded are not removed.

## See Also

### Related Documentation

- [Image Unit Tutorial](https://developer.apple.com/library/archive/documentation/GraphicsImaging/Conceptual/ImageUnitTutorial/Introduction/Introduction.html#//apple_ref/doc/uid/TP40004531)
- [Core Image Programming Guide](https://developer.apple.com/library/archive/documentation/GraphicsImaging/Conceptual/CoreImaging/ci_intro/ci_intro.html#//apple_ref/doc/uid/TP30001185)

### Deprecated

- [`load(_:allowExecutableCode:)`](load(__allowexecutablecode_)~132db1.md) — Loads filters from an image unit that have the appropriate executable status. *(deprecated)*
