---
title: "makeSignpostID()"
path: /documentation/os/ossignposter/makesignpostid()
url: https://developer.apple.com/documentation/os/ossignposter/makesignpostid()
kind: method
module: os
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+"
---

# makeSignpostID()

*Instance Method*

Returns an identifier that’s unique within the scope of the signposter.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+

```swift
func makeSignpostID() -> OSSignpostID
```

## Return Value

A signpost ID that you use to match an interval’s signposts.

## Mentioned in

- [Recording Performance Data](../recording-performance-data.md)

## Discussion

The signposter uses a signpost ID to pair the beginning and the end of a signposted interval, which is necessary because multiple intervals with the same configuration and scope can be in-flight simultaneously.

Use this method instead of [`init(log:)`](../ossignpostid/init(log_)~4ec0e1.md).

## See Also

### Generating Signpost IDs

- [`makeSignpostID(from:)`](makesignpostid(from_)~ef99e6.md) — Returns an identifier that the signposter derives from the specified object.
- [`OSSignpostID`](../ossignpostid.md) — An identifier that disambiguates signposted intervals.
