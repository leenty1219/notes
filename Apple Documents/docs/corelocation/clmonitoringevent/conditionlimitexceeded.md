---
title: "conditionLimitExceeded"
path: /documentation/corelocation/clmonitoringevent/conditionlimitexceeded
url: https://developer.apple.com/documentation/corelocation/clmonitoringevent/conditionlimitexceeded
kind: property
module: Core Location
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+"
---

# conditionLimitExceeded

*Instance Property*

A Boolean value that indicates whether the app receives location updates based on other monitoring conditions.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+

```occ
@property (nonatomic, readonly) BOOL conditionLimitExceeded;
```

## Discussion

If this property is [`true`](../../swift/true.md), then the app isn’t receiving location updates because it’s monitoring too many other conditions of this type.

## See Also

### Event states

- [`accuracyLimited`](accuracylimited.md) — A Boolean value that indicates whether the app receives accuracy-limited location updates.
- [`authorizationDenied`](authorizationdenied.md) — A Boolean value that indicates whether the app has local authorization.
- [`authorizationDeniedGlobally`](authorizationdeniedglobally.md) — A Boolean value that indicates whether the app has system-wide authorization.
- [`authorizationRequestInProgress`](authorizationrequestinprogress.md)
- [`authorizationRestricted`](authorizationrestricted.md) — A Boolean value that indicates whether the app can make authorization changes.
- [`conditionUnsupported`](conditionunsupported.md) — A Boolean value that indicates whether the app receives location updates based on the supported condition.
- [`insufficientlyInUse`](insufficientlyinuse.md) — A Boolean value that indicates whether the app receives location updates because it’s insufficiently in use.
- [`persistenceUnavailable`](persistenceunavailable.md) — A Boolean value that indicates whether it receives location updates based on successful persistence.
- [`serviceSessionRequired`](servicesessionrequired.md)
