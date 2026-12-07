---
title: "willChange(_:valuesAt:forKey:)"
path: /documentation/objectivec/nsobject-swift.class/willchange(_:valuesat:forkey:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/willchange(_:valuesat:forkey:)
kind: method
module: Objective-C Runtime
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# willChange(_:valuesAt:forKey:)

*Instance Method*

Informs the observed object that the specified change is about to be executed at given indexes for a specified ordered to-many relationship.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func willChange(_ changeKind: NSKeyValueChange, valuesAt indexes: IndexSet, forKey key: String)
```

## Parameters

- `changeKind`: The type of change that is about to be made.
- `indexes`: The indexes of the to-many relationship that will be affected by the change.
- `key`: The name of a property that is an ordered to-many relationship.

## Discussion

Use this method when implementing key-value-observing compliance manually.

> **Important**
>
>  After the values have been changed, a corresponding [`didChange(_:valuesAt:forKey:)`](didchange(__valuesat_forkey_)~5bde18.md) must be invoked with the same parameters.

### Special Considerations

You rarely need to override this method in subclasses, but if you do, be sure to call `super`.

## See Also

### Notifying Observers of Changes

- [`willChangeValue(forKey:)`](willchangevalue(forkey_)~3170fc.md) — Informs the observed object that the value of a given property is about to change.
- [`didChangeValue(forKey:)`](didchangevalue(forkey_)~c8fa6e.md) — Informs the observed object that the value of a given property has changed.
- [`didChange(_:valuesAt:forKey:)`](didchange(__valuesat_forkey_)~5bde18.md) — Informs the observed object that the specified change has occurred on the indexes for a specified ordered to-many relationship.
- [`willChangeValue(forKey:withSetMutation:using:)`](willchangevalue(forkey_withsetmutation_using_)~b32cf8.md) — Informs the observed object that the specified change is about to be made to a specified unordered to-many relationship.
- [`didChangeValue(forKey:withSetMutation:using:)`](didchangevalue(forkey_withsetmutation_using_)~4079e4.md) — Informs the observed object that the specified change was made to a specified unordered to-many relationship.
