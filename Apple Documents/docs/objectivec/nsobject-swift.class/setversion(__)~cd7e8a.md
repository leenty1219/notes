---
title: "setVersion(_:)"
path: /documentation/objectivec/nsobject-swift.class/setversion(_:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/setversion(_:)
kind: method
module: Objective-C Runtime
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# setVersion(_:)

*Type Method*

Sets the receiver’s version number.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
class func setVersion(_ aVersion: Int)
```

## Parameters

- `aVersion`: The version number for the receiver.

## Discussion

The version number is helpful when instances of the class are to be archived and reused later. The default version is `0`.

### Special Considerations

The version number applies to `NSArchiver`/`NSUnarchiver`, but not to `NSKeyedArchiver`/`NSKeyedUnarchiver`.  A keyed archiver does not encode class version numbers.

## See Also

### Archiving

- [`awakeAfter(using:)`](awakeafter(using_)~8e42ec.md) — Overridden by subclasses to substitute another object in place of the object that was decoded and subsequently received this message.
- [`classForArchiver`](classforarchiver.md) — The class to substitute for the receiver’s own class during archiving.
- [`classForCoder`](classforcoder.md) — Overridden by subclasses to substitute a class other than its own during coding.
- [`classForKeyedArchiver`](classforkeyedarchiver.md) — Subclasses to substitute a new class for instances during keyed archiving.
- [`classFallbacksForKeyedArchiver()`](classfallbacksforkeyedarchiver().md) — Overridden to return the names of classes that can be used to decode objects if their class is unavailable.
- [`classForKeyedUnarchiver()`](classforkeyedunarchiver().md) — Overridden by subclasses to substitute a new class during keyed unarchiving.
- [`replacementObject(for:)`](replacementobject(for_)-8ih2x~08fca3.md) — Overridden by subclasses to substitute another object for itself during archiving. *(deprecated)*
- [`replacementObject(for:)`](replacementobject(for_)-2l8ox~1c273a.md) — Overridden by subclasses to substitute another object for itself during encoding.
- [`replacementObject(for:)`](replacementobject(for_)-60vwc~736ac0.md) — Overridden by subclasses to substitute another object for itself during keyed archiving.
- [`version()`](version().md) — Returns the version number assigned to the class.
