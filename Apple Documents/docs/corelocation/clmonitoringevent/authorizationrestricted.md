---
title: "authorizationRestricted"
path: /documentation/corelocation/clmonitoringevent/authorizationrestricted
url: https://developer.apple.com/documentation/corelocation/clmonitoringevent/authorizationrestricted
kind: property
module: Core Location
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+"
---

# authorizationRestricted

*Instance Property*

A Boolean value that indicates whether the app can make authorization changes.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+

```occ
@property (nonatomic, readonly) BOOL authorizationRestricted;
```

## See Also

### Event states

- [`accuracyLimited`](accuracylimited.md) — A Boolean value that indicates whether the app receives accuracy-limited location updates.
- [`authorizationDenied`](authorizationdenied.md) — A Boolean value that indicates whether the app has local authorization.
- [`authorizationDeniedGlobally`](authorizationdeniedglobally.md) — A Boolean value that indicates whether the app has system-wide authorization.
- [`authorizationRequestInProgress`](authorizationrequestinprogress.md)
- [`conditionLimitExceeded`](conditionlimitexceeded.md) — A Boolean value that indicates whether the app receives location updates based on other monitoring conditions.
- [`conditionUnsupported`](conditionunsupported.md) — A Boolean value that indicates whether the app receives location updates based on the supported condition.
- [`insufficientlyInUse`](insufficientlyinuse.md) — A Boolean value that indicates whether the app receives location updates because it’s insufficiently in use.
- [`persistenceUnavailable`](persistenceunavailable.md) — A Boolean value that indicates whether it receives location updates based on successful persistence.
- [`serviceSessionRequired`](servicesessionrequired.md)
