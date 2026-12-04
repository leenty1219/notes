---
title: "allowEvaluation()"
path: /documentation/foundation/nssortdescriptor/allowevaluation()
url: https://developer.apple.com/documentation/foundation/nssortdescriptor/allowevaluation()
kind: method
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# allowEvaluation()

*Instance Method*

Forces a securely decoded sort descriptor to allow evaluation.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func allowEvaluation()
```

## Discussion

When securely decoding [`NSSortDescriptor`](../nssortdescriptor.md) objects that are encoded using [`NSSecureCoding`](../nssecurecoding.md), evaluation is disabled because it is potentially unsafe to evaluate descriptors you get out of an archive.

Before you enable evaluation, you should validate key paths, selectors, and related properties to ensure no erroneous or malicious code will be executed. Once you’ve preflighted the sort descriptor, you can enable the sort descriptor for evaluation by calling [`allowEvaluation()`](allowevaluation().md).

## See Also

### Using Sort Descriptors

- [`compare(_:to:)`](compare(__to_)~ccc8e7.md) — Returns a comparison result value that indicates the sort order of two objects.
- [`reversedSortDescriptor`](reversedsortdescriptor.md) — Returns a sort descriptor that reverses the sort order.
