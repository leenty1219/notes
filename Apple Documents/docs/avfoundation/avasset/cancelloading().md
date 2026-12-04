---
title: "cancelLoading()"
path: /documentation/avfoundation/avasset/cancelloading()
url: https://developer.apple.com/documentation/avfoundation/avasset/cancelloading()
kind: method
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# cancelLoading()

*Instance Method*

Cancels all pending requests to asynchronously load property values.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func cancelLoading()
```

## Discussion

Calling this method cancels pending requests to load an asset’s property values. Call this method only when you’re done using an asset and you want to cancel any outstanding requests. Deallocating an asset implicitly calls this method if loading requests are still pending.
