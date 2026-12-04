---
title: "allowKeyPathsForPropertiesProvided(by:recursive:)"
path: /documentation/foundation/predicatecodableconfiguration/allowkeypathsforpropertiesprovided(by:recursive:)
url: https://developer.apple.com/documentation/foundation/predicatecodableconfiguration/allowkeypathsforpropertiesprovided(by:recursive:)
kind: method
module: Foundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# allowKeyPathsForPropertiesProvided(by:recursive:)

*Instance Method*

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
mutating func allowKeyPathsForPropertiesProvided<T>(by type: T.Type, recursive: Bool = false) where T : PredicateCodableKeyPathProviding
```

## See Also

### Allowing types and key paths

- [`allow(_:)`](allow(__)~fe3435.md)
- [`allowPartialType(_:identifier:)`](allowpartialtype(__identifier_)~f8971f.md)
- [`allowType(_:identifier:)`](allowtype(__identifier_)~ae1b5c.md)
