---
title: "discard()"
path: /documentation/healthkit/hkquantityseriessamplebuilder/discard()
url: https://developer.apple.com/documentation/healthkit/hkquantityseriessamplebuilder/discard()
kind: method
module: HealthKit
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 5.0+"
---

# discard()

*Instance Method*

Discards all previously collected data and invalidates the builder.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 5.0+

```swift
func discard()
```

## See Also

### Ending the Collection

- [`finishSeries(metadata:completion:)`](finishseries(metadata_completion_)~809e6c.md) — Finalizes the series and returns the resulting quantity samples.
- [`finishSeries(metadata:endDate:completion:)`](finishseries(metadata_enddate_completion_)~818a27.md) — Finalizes the series with the provided end date, and returns the resulting quantity samples.
