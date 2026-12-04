---
title: "CMTimeMakeFromDictionary(_:)"
path: /documentation/coremedia/cmtimemakefromdictionary(_:)
url: https://developer.apple.com/documentation/coremedia/cmtimemakefromdictionary(_:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMTimeMakeFromDictionary(_:)

*Function*

Creates a time from a dictionary representation of its fields.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMTimeMakeFromDictionary(_ dictionaryRepresentation: CFDictionary?) -> CMTime
```

## Parameters

- `dictionaryRepresentation`: A dictionary created from a call to [`CMTimeCopyAsDictionary(_:allocator:)`](cmtimecopyasdictionary(__allocator_)~b9ce1c.md).

## Return Value

A time structure.

## Discussion

For keys in the dictionary, see [Dictionary Keys](cmtime-dictionary-keys.md).

## See Also

### Creating a Time

- [`CMTimeMake(value:timescale:)`](cmtimemake(value_timescale_)~2175f3.md) — Creates a time with a value and timescale.
- [`CMTimeMakeWithEpoch(value:timescale:epoch:)`](cmtimemakewithepoch(value_timescale_epoch_)~9a9423.md) — Creates a time with a value, timescale, and epoch.
- [`CMTimeMakeWithSeconds(_:preferredTimescale:)`](cmtimemakewithseconds(__preferredtimescale_)~bd7647.md) — Creates a time that represents a number of seconds in a preferred timescale.
