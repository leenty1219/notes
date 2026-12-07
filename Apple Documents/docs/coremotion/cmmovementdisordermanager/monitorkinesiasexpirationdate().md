---
title: "monitorKinesiasExpirationDate()"
path: /documentation/coremotion/cmmovementdisordermanager/monitorkinesiasexpirationdate()
url: https://developer.apple.com/documentation/coremotion/cmmovementdisordermanager/monitorkinesiasexpirationdate()
kind: method
module: Core Motion
platforms: "watchOS 5.0+"
---

# monitorKinesiasExpirationDate()

*Instance Method*

Returns the expiration date for the most recent monitoring period.

**Availability:** watchOS 5.0+

```swift
func monitorKinesiasExpirationDate() -> Date?
```

## Return Value

The current expiration date, or `nil` if you have not yet begun monitoring.

## Discussion

This date is set when you call the [`monitorKinesias(forDuration:)`](monitorkinesias(forduration_)~aea493.md) method. You can extend the date by calling [`monitorKinesias(forDuration:)`](monitorkinesias(forduration_)~aea493.md) again; however, you can’t shorten the monitoring duration.

You can use the expiration date to determine whether you are currently monitoring the user.

```swift
guard let experiationDate = movementDisorderManager.monitorKinesiasExpirationDate() else {
    // You haven't started monitoring the user.
    return
}

if experiationDate > Date() {
    // Currently monitoring the user.
} else {
    // The monitoring period has ended.
}
```

## See Also

### Recording Movement Disorders

- [`monitorKinesias(forDuration:)`](monitorkinesias(forduration_)~aea493.md) — Calculate and store tremor and dyskinetic symptom results for the duration of the specified time interval.
