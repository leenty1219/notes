---
title: "CFCharacterSetGetPredefined(_:)"
path: /documentation/corefoundation/cfcharactersetgetpredefined(_:)
url: https://developer.apple.com/documentation/corefoundation/cfcharactersetgetpredefined(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFCharacterSetGetPredefined(_:)

*Function*

Returns a predefined character set.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFCharacterSetGetPredefined(_ theSetIdentifier: CFCharacterSetPredefinedSet) -> CFCharacterSet!
```

## Parameters

- `theSetIdentifier`: A predefined character set. See [Predefined CFCharacterSet Selector Values](predefined_cfcharacterset_selector_values.md) for the list of available character sets.

## Return Value

A predefined character set. This instance is owned by Core Foundation.
