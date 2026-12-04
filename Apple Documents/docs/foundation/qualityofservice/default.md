---
title: "QualityOfService.default"
path: /documentation/foundation/qualityofservice/default
url: https://developer.apple.com/documentation/foundation/qualityofservice/default
kind: case
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# QualityOfService.default

*Case*

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
case `default`
```

## Discussion

Indicates no explicit quality of service information. Whenever possible, an appropriate quality of service is determined from available sources. Otherwise, some quality of service level between `NSQualityOfServiceUserInteractive` and `NSQualityOfServiceUtility` is used.

## See Also

### Constants

- [`QualityOfService.userInteractive`](userinteractive.md)
- [`QualityOfService.userInitiated`](userinitiated.md)
- [`QualityOfService.utility`](utility.md)
- [`QualityOfService.background`](background.md)
