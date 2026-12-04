---
title: "classForCoder"
path: /documentation/objectivec/nsobject-swift.class/classforcoder
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/classforcoder
kind: property
module: Objective-C Runtime
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# classForCoder

*Instance Property*

Overridden by subclasses to substitute a class other than its own during coding.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var classForCoder: AnyClass { get }
```

## Discussion

This method is invoked by `NSCoder`. `NSObject`‘s implementation returns the receiver’s class. The private subclasses of a class cluster substitute the name of their public superclass when being archived.

## See Also

### Archiving

- [`awakeAfter(using:)`](awakeafter(using_)~8e42ec.md) — Overridden by subclasses to substitute another object in place of the object that was decoded and subsequently received this message.
- [`classForArchiver`](classforarchiver.md) — The class to substitute for the receiver’s own class during archiving.
- [`classForKeyedArchiver`](classforkeyedarchiver.md) — Subclasses to substitute a new class for instances during keyed archiving.
- [`classFallbacksForKeyedArchiver()`](classfallbacksforkeyedarchiver().md) — Overridden to return the names of classes that can be used to decode objects if their class is unavailable.
- [`classForKeyedUnarchiver()`](classforkeyedunarchiver().md) — Overridden by subclasses to substitute a new class during keyed unarchiving.
- [`replacementObject(for:)`](replacementobject(for_)-8ih2x~08fca3.md) — Overridden by subclasses to substitute another object for itself during archiving. *(deprecated)*
- [`replacementObject(for:)`](replacementobject(for_)-2l8ox~1c273a.md) — Overridden by subclasses to substitute another object for itself during encoding.
- [`replacementObject(for:)`](replacementobject(for_)-60vwc~736ac0.md) — Overridden by subclasses to substitute another object for itself during keyed archiving.
- [`setVersion(_:)`](setversion(__)~cd7e8a.md) — Sets the receiver’s version number.
- [`version()`](version().md) — Returns the version number assigned to the class.
