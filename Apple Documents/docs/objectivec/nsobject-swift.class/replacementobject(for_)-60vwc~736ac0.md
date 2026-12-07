---
title: "replacementObject(for:)"
path: /documentation/objectivec/nsobject-swift.class/replacementobject(for:)-60vwc
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/replacementobject(for:)-60vwc
kind: method
module: Objective-C Runtime
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# replacementObject(for:)

*Instance Method*

Overridden by subclasses to substitute another object for itself during keyed archiving.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func replacementObject(for archiver: NSKeyedArchiver) -> Any?
```

## Parameters

- `archiver`: A keyed archiver creating an archive.

## Return Value

The object encode instead of the receiver (if different).

## Discussion

This method is called only if no replacement mapping for the object has been set up in the encoder (for example, due to a previous call of [`replacementObject(for:)`](replacementobject(for_)-60vwc~736ac0.md) to that object).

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
- [`setVersion(_:)`](setversion(__)~cd7e8a.md) — Sets the receiver’s version number.
- [`version()`](version().md) — Returns the version number assigned to the class.
