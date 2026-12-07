---
title: "discard()"
path: /documentation/healthkit/hkseriesbuilder/discard()
url: https://developer.apple.com/documentation/healthkit/hkseriesbuilder/discard()
kind: method
module: HealthKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# discard()

*Instance Method*

Invalidates the builder and discards the collected data.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
func discard()
```

## Discussion

Any further calls to the builder raise an exception.
