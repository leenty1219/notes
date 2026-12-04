---
title: "needsDisambiguationError(among:dialog:)"
path: /documentation/appintents/intentparameter/needsdisambiguationerror(among:dialog:)
url: https://developer.apple.com/documentation/appintents/intentparameter/needsdisambiguationerror(among:dialog:)
kind: method
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# needsDisambiguationError(among:dialog:)

*Instance Method*

Returns a `restartPerform` error with context for the user to disambiguate amongst an array of values from for this parameter and re-perform the intent with the new value.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
final func needsDisambiguationError(among itemsToDisambiguate: [Value.ValueType], dialog: IntentDialog? = nil) -> AppIntentError
```

## Parameters

- `itemsToDisambiguate`: The list of items to be presented to the user for disambiguation
- `dialog`: A custom dialog that may be used when prompting the user for the value

## Return Value

An error that should be thrown within the intent `perform()` method.

## See Also

### Requesting disambiguation

- [`requestDisambiguation(among:dialog:)`](requestdisambiguation(among_dialog_)~e2b4ce.md) — Request that the user disambiguate amongst an array of values for this parameter.
