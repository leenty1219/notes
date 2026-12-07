---
title: "resolve(from:context:)"
path: /documentation/appintents/resolver/resolve(from:context:)
url: https://developer.apple.com/documentation/appintents/resolver/resolve(from:context:)
kind: method
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# resolve(from:context:)

*Instance Method*

Converts the specified value into the expected data type.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
func resolve(from input: Self.Input, context: IntentParameterContext<Self.Output>) async throws -> Self.Output?
```

## Parameters

- `input`: The value to convert.
- `context`: Contextual resolution information, including resolution source and information about the associated parameter if applicable.

## Return Value

The converted value, or `nil` if conversion fails.

## See Also

### Resolving the type

- [`Input`](input.md)
- [`Output`](output.md)
