---
title: "discoverAllUserIdentitiesResultBlock"
path: /documentation/cloudkit/ckdiscoveralluseridentitiesoperation/discoveralluseridentitiesresultblock
url: https://developer.apple.com/documentation/cloudkit/ckdiscoveralluseridentitiesoperation/discoveralluseridentitiesresultblock
kind: property
module: CloudKit
platforms: "iOS 15.0+ (deprecated 17.0), iPadOS 15.0+ (deprecated 17.0), Mac Catalyst 15.0+ (deprecated 17.0), macOS 12.0+ (deprecated 14.0), visionOS, watchOS 8.0+ (deprecated 10.0)"
---

# discoverAllUserIdentitiesResultBlock

*Instance Property*

The closure to execute when the operation finishes.

**Availability:** iOS 15.0+ (deprecated 17.0), iPadOS 15.0+ (deprecated 17.0), Mac Catalyst 15.0+ (deprecated 17.0), macOS 12.0+ (deprecated 14.0), visionOS, watchOS 8.0+ (deprecated 10.0)

```swift
var discoverAllUserIdentitiesResultBlock: ((Result<Void, any Error>) -> Void)? { get set }
```

## Discussion

The closure returns no value and takes the following parameter:

- A [`Result`](../../swift/result.md) that contains either:

  - A successful `Result`, or
  - An error that contains information about a problem encountered fetching the user identities.

The closure executes only once, and represents your final opportunity to process the operation’s results. The closure executes serially with respect to the other closures of the operation.

Update the value of this property before you execute the operation or submit it to a queue.
