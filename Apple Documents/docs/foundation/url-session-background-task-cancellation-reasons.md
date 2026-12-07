---
title: "URL Session Background Task Cancellation Reasons"
path: /documentation/foundation/url-session-background-task-cancellation-reasons
url: https://developer.apple.com/documentation/foundation/url-session-background-task-cancellation-reasons
kind: collectionGroup
module: Foundation
---

# URL Session Background Task Cancellation Reasons

*API Collection*

Reasons that indicate why the system canceled a background task.

## Topics

### Cancellation reasons

- [`NSURLErrorCancelledReasonBackgroundUpdatesDisabled`](nsurlerrorcancelledreasonbackgroundupdatesdisabled.md) — A reason that indicates the system canceled the background task because background tasks are disabled.
- [`NSURLErrorCancelledReasonInsufficientSystemResources`](nsurlerrorcancelledreasoninsufficientsystemresources.md) — A reason that indicates the system canceled the background task because it lacks sufficient resources to perform the task.
- [`NSURLErrorCancelledReasonUserForceQuitApplication`](nsurlerrorcancelledreasonuserforcequitapplication.md) — A reason that indicates the system canceled the background task because the user force-quit the application.

## See Also

### Keys

- [`NSURLErrorFailingURLErrorKey`](nsurlerrorfailingurlerrorkey.md) — The URL which caused a load to fail.
- [`NSURLErrorFailingURLPeerTrustErrorKey`](nsurlerrorfailingurlpeertrusterrorkey.md) — The state of a failed SSL handshake.
- [`NSURLErrorFailingURLStringErrorKey`](nsurlerrorfailingurlstringerrorkey.md) — The URL which caused a load to fail. *(deprecated)*
- [`NSURLErrorBackgroundTaskCancelledReasonKey`](nsurlerrorbackgroundtaskcancelledreasonkey.md) — A key in the error dictionary that provides the reason for canceling a background task.
- [`NSURLErrorNetworkUnavailableReasonKey`](nsurlerrornetworkunavailablereasonkey.md) — The reason the network was unavailable for a task.
- [`URLError.NetworkUnavailableReason`](urlerror/networkunavailablereason-swift.enum.md) — An enumeration of reasons explaining why a task couldn’t satisfy networking constraints.
