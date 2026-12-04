---
title: "classForKeyedUnarchiver()"
path: /documentation/objectivec/nsobject-swift.class/classforkeyedunarchiver()
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/classforkeyedunarchiver()
kind: method
module: Objective-C Runtime
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# classForKeyedUnarchiver()

*Type Method*

Overridden by subclasses to substitute a new class during keyed unarchiving.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
class func classForKeyedUnarchiver() -> AnyClass
```

## Return Value

The class to substitute for the receiver during keyed unarchiving.

## Discussion

During keyed unarchiving, instances of the receiver will be decoded as members of the returned class. This method overrides the results of the decoder’s class and instance name to class encoding tables.

## See Also

### Archiving

- [`awakeAfter(using:)`](awakeafter(using_)~8e42ec.md) — Overridden by subclasses to substitute another object in place of the object that was decoded and subsequently received this message.
- [`classForArchiver`](classforarchiver.md) — The class to substitute for the receiver’s own class during archiving.
- [`classForCoder`](classforcoder.md) — Overridden by subclasses to substitute a class other than its own during coding.
- [`classForKeyedArchiver`](classforkeyedarchiver.md) — Subclasses to substitute a new class for instances during keyed archiving.
- [`classFallbacksForKeyedArchiver()`](classfallbacksforkeyedarchiver().md) — Overridden to return the names of classes that can be used to decode objects if their class is unavailable.
- [`replacementObject(for:)`](replacementobject(for_)-8ih2x~08fca3.md) — Overridden by subclasses to substitute another object for itself during archiving. *(deprecated)*
- [`replacementObject(for:)`](replacementobject(for_)-2l8ox~1c273a.md) — Overridden by subclasses to substitute another object for itself during encoding.
- [`replacementObject(for:)`](replacementobject(for_)-60vwc~736ac0.md) — Overridden by subclasses to substitute another object for itself during keyed archiving.
- [`setVersion(_:)`](setversion(__)~cd7e8a.md) — Sets the receiver’s version number.
- [`version()`](version().md) — Returns the version number assigned to the class.
