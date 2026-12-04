---
title: "requestDisambiguation(among:dialog:)"
path: /documentation/appintents/intentparameter/requestdisambiguation(among:dialog:)
url: https://developer.apple.com/documentation/appintents/intentparameter/requestdisambiguation(among:dialog:)
kind: method
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# requestDisambiguation(among:dialog:)

*Instance Method*

Request that the user disambiguate amongst an array of values for this parameter.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
final func requestDisambiguation(among itemsToDisambiguate: [Value.ValueType], dialog: IntentDialog? = nil) async throws -> Value.ValueType
```

## Parameters

- `itemsToDisambiguate`: The list of items to be presented to the user for disambiguation
- `dialog`: A custom dialog that may be used when prompting the user for the value

## Return Value

The value supplied by the user

## See Also

### Requesting disambiguation

- [`needsDisambiguationError(among:dialog:)`](needsdisambiguationerror(among_dialog_)~99fa1f.md) — Returns a `restartPerform` error with context for the user to disambiguate amongst an array of values from for this parameter and re-perform the intent with the new value.
