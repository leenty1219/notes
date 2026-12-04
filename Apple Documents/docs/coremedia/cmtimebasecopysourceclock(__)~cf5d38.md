---
title: "CMTimebaseCopySourceClock(_:)"
path: /documentation/coremedia/cmtimebasecopysourceclock(_:)
url: https://developer.apple.com/documentation/coremedia/cmtimebasecopysourceclock(_:)
kind: func
module: Core Media
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMTimebaseCopySourceClock(_:)

*Function*

Returns the immediate source clock of a timebase.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMTimebaseCopySourceClock(_ timebase: CMTimebase) -> CMClock?
```

## See Also

### Copying Timebases

- [`CMTimebaseCopySource(_:)`](cmtimebasecopysource(__)~f72273.md) — Returns the immediate source — either a clock or timebase — of a timebase.
- [`CMTimebaseCopySourceTimebase(_:)`](cmtimebasecopysourcetimebase(__)~1b1a30.md) — Returns the immediate source timebase of a timebase.
- [`CMTimebaseCopyUltimateSourceClock(_:)`](cmtimebasecopyultimatesourceclock(__)~f1b51c.md) — Returns the source clock that’s the source of all of a timebase’s source timebases.
