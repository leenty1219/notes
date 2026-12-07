---
title: "removeSuite(named:)"
path: /documentation/foundation/userdefaults/removesuite(named:)
url: https://developer.apple.com/documentation/foundation/userdefaults/removesuite(named:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# removeSuite(named:)

*Instance Method*

Removes the specified domain from the search list of the current object.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func removeSuite(named suiteName: String)
```

## Parameters

- `suiteName`: The bundle identifier for the domain you want to remove. Specify the same string you used when you added the domain.

## See Also

### Adding and removing search domains

- [`addSuite(named:)`](addsuite(named_)~00daea.md) — Inserts settings for the specified domain into the search list of the current object.
