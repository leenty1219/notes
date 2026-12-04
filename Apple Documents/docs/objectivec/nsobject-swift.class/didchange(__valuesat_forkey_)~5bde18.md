---
title: "didChange(_:valuesAt:forKey:)"
path: /documentation/objectivec/nsobject-swift.class/didchange(_:valuesat:forkey:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/didchange(_:valuesat:forkey:)
kind: method
module: Objective-C Runtime
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# didChange(_:valuesAt:forKey:)

*Instance Method*

Informs the observed object that the specified change has occurred on the indexes for a specified ordered to-many relationship.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func didChange(_ changeKind: NSKeyValueChange, valuesAt indexes: IndexSet, forKey key: String)
```

## Parameters

- `changeKind`: The type of change that was made.
- `indexes`: The indexes of the to-many relationship that were affected by the change.
- `key`: The name of a property that is an ordered to-many relationship.

## Discussion

Use this method when implementing key-value-observing compliance manually.

### Special Considerations

You rarely need to override this method in subclasses, but if you do, be sure to call `super`. Calls to this method are always paired with a matching call to [`willChange(_:valuesAt:forKey:)`](willchange(__valuesat_forkey_)~a9aa2b.md).

## See Also

### Notifying Observers of Changes

- [`willChangeValue(forKey:)`](willchangevalue(forkey_)~3170fc.md) — Informs the observed object that the value of a given property is about to change.
- [`didChangeValue(forKey:)`](didchangevalue(forkey_)~c8fa6e.md) — Informs the observed object that the value of a given property has changed.
- [`willChange(_:valuesAt:forKey:)`](willchange(__valuesat_forkey_)~a9aa2b.md) — Informs the observed object that the specified change is about to be executed at given indexes for a specified ordered to-many relationship.
- [`willChangeValue(forKey:withSetMutation:using:)`](willchangevalue(forkey_withsetmutation_using_)~b32cf8.md) — Informs the observed object that the specified change is about to be made to a specified unordered to-many relationship.
- [`didChangeValue(forKey:withSetMutation:using:)`](didchangevalue(forkey_withsetmutation_using_)~4079e4.md) — Informs the observed object that the specified change was made to a specified unordered to-many relationship.
