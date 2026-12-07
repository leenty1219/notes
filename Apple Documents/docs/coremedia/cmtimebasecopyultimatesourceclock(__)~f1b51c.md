---
title: "CMTimebaseCopyUltimateSourceClock(_:)"
path: /documentation/coremedia/cmtimebasecopyultimatesourceclock(_:)
url: https://developer.apple.com/documentation/coremedia/cmtimebasecopyultimatesourceclock(_:)
kind: func
module: Core Media
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMTimebaseCopyUltimateSourceClock(_:)

*Function*

Returns the source clock that’s the source of all of a timebase’s source timebases.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMTimebaseCopyUltimateSourceClock(_ timebase: CMTimebase) -> CMClock
```

## See Also

### Copying Timebases

- [`CMTimebaseCopySource(_:)`](cmtimebasecopysource(__)~f72273.md) — Returns the immediate source — either a clock or timebase — of a timebase.
- [`CMTimebaseCopySourceClock(_:)`](cmtimebasecopysourceclock(__)~cf5d38.md) — Returns the immediate source clock of a timebase.
- [`CMTimebaseCopySourceTimebase(_:)`](cmtimebasecopysourcetimebase(__)~1b1a30.md) — Returns the immediate source timebase of a timebase.
