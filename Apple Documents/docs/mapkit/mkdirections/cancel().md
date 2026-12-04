---
title: "cancel()"
path: /documentation/mapkit/mkdirections/cancel()
url: https://developer.apple.com/documentation/mapkit/mkdirections/cancel()
kind: method
module: MapKit
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+"
---

# cancel()

*Instance Method*

Cancels a pending request.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+

```swift
func cancel()
```

## Discussion

After canceling a request, you can call the [`calculate(completionHandler:)`](calculate(completionhandler_)~dae4d1.md) method again (if you want) to restart the request process.

## See Also

### Managing the request

- [`isCalculating`](iscalculating.md) — A Boolean value that indicates whether a request is in process.
