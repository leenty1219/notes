---
title: "disallowKeyPathsForPropertiesProvided(by:recursive:)"
path: /documentation/foundation/predicatecodableconfiguration/disallowkeypathsforpropertiesprovided(by:recursive:)
url: https://developer.apple.com/documentation/foundation/predicatecodableconfiguration/disallowkeypathsforpropertiesprovided(by:recursive:)
kind: method
module: Foundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# disallowKeyPathsForPropertiesProvided(by:recursive:)

*Instance Method*

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
mutating func disallowKeyPathsForPropertiesProvided<T>(by type: T.Type, recursive: Bool = false) where T : PredicateCodableKeyPathProviding
```

## See Also

### Disallowing types and key paths

- [`disallowPartialType(_:)`](disallowpartialtype(__)~475a65.md)
- [`disallowType(_:)`](disallowtype(__)~a2922a.md)
