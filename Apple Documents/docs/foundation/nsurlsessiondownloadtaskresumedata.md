---
title: "NSURLSessionDownloadTaskResumeData"
path: /documentation/foundation/nsurlsessiondownloadtaskresumedata
url: https://developer.apple.com/documentation/foundation/nsurlsessiondownloadtaskresumedata
kind: var
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSURLSessionDownloadTaskResumeData

*Global Variable*

A key in the error dictionary that provides resume data.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let NSURLSessionDownloadTaskResumeData: String
```

## Mentioned in

- [Pausing and resuming downloads](pausing-and-resuming-downloads.md)

## Discussion

When a transfer error occurs or when you call the [`cancel(byProducingResumeData:)`](urlsessiondownloadtask/cancel(byproducingresumedata_)~3b2466.md) method, the delegate object or completion handler gets an [`NSError`](nserror.md) object. If the transfer is resumable, that error object’s `userInfo` dictionary contains a value for this key. To resume the transfer, your app can pass that value to the [`downloadTask(withResumeData:)`](urlsession/downloadtask(withresumedata_)~beaf19.md) or [`downloadTask(withResumeData:completionHandler:)`](urlsession/downloadtask(withresumedata_completionhandler_)~4cac9f.md) method.

## See Also

### User info dictionary keys

- [`NSURLErrorBackgroundTaskCancelledReasonKey`](nsurlerrorbackgroundtaskcancelledreasonkey.md) — A key in the error dictionary that provides the reason for canceling a background task.
