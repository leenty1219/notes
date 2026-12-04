---
title: "replacementObject(for:)"
path: /documentation/objectivec/nsobject-swift.class/replacementobject(for:)-8ih2x
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/replacementobject(for:)-8ih2x
kind: method
module: Objective-C Runtime
platforms: "iOS 2.0+ (deprecated 11.0), iPadOS 2.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# replacementObject(for:)

*Instance Method*

Overridden by subclasses to substitute another object for itself during archiving.

**Availability:** iOS 2.0+ (deprecated 11.0), iPadOS 2.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```swift
func replacementObject(for archiver: NSArchiver) -> Any?
```

## Parameters

- `archiver`: The archiver creating an archive.

## Return Value

The object to substitute for the receiver during archiving.

## Discussion

This method is invoked by `NSArchiver`. `NSObject`’s implementation returns the object returned by [`replacementObject(for:)`](replacementobject(for_)-2l8ox~1c273a.md).

## See Also

### Archiving

- [`awakeAfter(using:)`](awakeafter(using_)~8e42ec.md) — Overridden by subclasses to substitute another object in place of the object that was decoded and subsequently received this message.
- [`classForArchiver`](classforarchiver.md) — The class to substitute for the receiver’s own class during archiving.
- [`classForCoder`](classforcoder.md) — Overridden by subclasses to substitute a class other than its own during coding.
- [`classForKeyedArchiver`](classforkeyedarchiver.md) — Subclasses to substitute a new class for instances during keyed archiving.
- [`classFallbacksForKeyedArchiver()`](classfallbacksforkeyedarchiver().md) — Overridden to return the names of classes that can be used to decode objects if their class is unavailable.
- [`classForKeyedUnarchiver()`](classforkeyedunarchiver().md) — Overridden by subclasses to substitute a new class during keyed unarchiving.
- [`replacementObject(for:)`](replacementobject(for_)-2l8ox~1c273a.md) — Overridden by subclasses to substitute another object for itself during encoding.
- [`replacementObject(for:)`](replacementobject(for_)-60vwc~736ac0.md) — Overridden by subclasses to substitute another object for itself during keyed archiving.
- [`setVersion(_:)`](setversion(__)~cd7e8a.md) — Sets the receiver’s version number.
- [`version()`](version().md) — Returns the version number assigned to the class.
