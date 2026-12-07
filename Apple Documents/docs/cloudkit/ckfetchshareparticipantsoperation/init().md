---
title: "init()"
path: /documentation/cloudkit/ckfetchshareparticipantsoperation/init()
url: https://developer.apple.com/documentation/cloudkit/ckfetchshareparticipantsoperation/init()
kind: init
module: CloudKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# init()

*Initializer*

Creates an empty operation.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
init()
```

## Discussion

You can use this operation only once.

> **Note**
>
> If you don’t set [`userIdentityLookupInfos`](useridentitylookupinfos.md) prior to executing the operation, it returns immediately with no results.

## See Also

### Creating an Operation

- [`init(userIdentityLookupInfos:)`](init(useridentitylookupinfos_)~148ea3.md) — Creates an operation for generating share participants from the specified user data.
