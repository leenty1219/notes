---
title: "HKQuery"
path: /documentation/healthkit/hkquery
url: https://developer.apple.com/documentation/healthkit/hkquery
kind: class
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# HKQuery

*Class*

An abstract class for all the query classes in HealthKit.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
class HKQuery
```

## Mentioned in

- [Dividing a HealthKit workout into activities](dividing-a-healthkit-workout-into-activities.md)

## Overview

The [`HKQuery`](hkquery.md) class is the basis for all the query objects that retrieve data from the HealthKit store. The [`HKQuery`](hkquery.md) class is an abstract class. You should never instantiate it directly. Instead, you always work with one of its concrete subclasses.

### Filter queries using predicates

All the concrete `HKQuery` subclasses take a predicate. You can use this predicate to filter the samples returned by the query. When HealthKit runs a query, it converts the predicate to SQL and executes the SQL on the underlying store. This has two important side effects.

- Predicates improve the performance of your query, both in terms of speed and memory usage. Because the store executes the predicate, it restricts the number of HealthKit objects that it instantiates and returns.
- Since the store executes these predicates, it limits the type of predicates that you can use. Specifically, HealthKit provides several predicate key paths (for example, [`HKPredicateKeyPathUUID`](hkpredicatekeypathuuid.md) and [`HKPredicateKeyPathMetadata`](hkpredicatekeypathmetadata.md)). You can create predicates using only these key paths.

## Topics

### Accessing properties

- [`predicate`](hkquery/predicate.md) — A predicate used to filter the objects returned from the HealthKit store.
- [`objectType`](hkquery/objecttype.md) — The type of objects being queried.
- [`sampleType`](hkquery/sampletype.md) — The type of objects being queried. *(deprecated)*

### Creating object predicates

- [`predicateForObject(with:)`](hkquery/predicateforobject(with_)~d7f930.md) — Returns a predicate that matches an object with the specified universally unique identifier (UUID).
- [`predicateForObjects(with:)`](hkquery/predicateforobjects(with_)~2bd05b.md) — Returns a predicate that matches the objects with the specified  universally unique identifiers (UUIDs).
- [`predicateForObjects(from:)`](hkquery/predicateforobjects(from_)-7j3p2~758742.md) — Returns a predicate that matches all the objects that were created by the provided source.
- [`predicateForObjects(from:)`](hkquery/predicateforobjects(from_)-89b4t~b9d998.md) — Returns a predicate that matches all the objects that were created by any of the provided sources.
- [`predicateForObjects(from:)`](hkquery/predicateforobjects(from_)-9h87f~4dfea2.md) — Returns a predicate that matches all the objects that were created by any of the provided devices.
- [`predicateForObjects(withDeviceProperty:allowedValues:)`](hkquery/predicateforobjects(withdeviceproperty_allowedvalues_)~1cf1b7.md) — Returns a predicate that matches all objects created by devices with the specified properties.
- [`predicateForObjects(from:)`](hkquery/predicateforobjects(from_)-1ar4g~26f41f.md) — Returns a predicate that matches all the objects that were created by any of the provided source revisions.
- [`predicateForObjects(withMetadataKey:)`](hkquery/predicateforobjects(withmetadatakey_)~50c536.md) — Returns a predicate that matches any object whose metadata contains the provided key.
- [`predicateForObjects(withMetadataKey:allowedValues:)`](hkquery/predicateforobjects(withmetadatakey_allowedvalues_)~0e555e.md) — Returns a predicate that matches objects based on the provided metadata key and an array of target values.
- [`predicateForObjects(withMetadataKey:operatorType:value:)`](hkquery/predicateforobjects(withmetadatakey_operatortype_value_)~768736.md) — Returns a predicate that matches objects based on the provided metadata key, value, and operator.
- [`predicateForObjectsWithNoCorrelation()`](hkquery/predicateforobjectswithnocorrelation().md) — Returns a predicate that matches all objects that are not associated with a HealthKit correlation.

### Creating sample predicates

- [`predicateForSamples(withStart:end:options:)`](hkquery/predicateforsamples(withstart_end_options_)~f9680d.md) — Returns a predicate for samples whose start and end dates fall within the specified time interval.
- [`HKQueryOptions`](hkqueryoptions.md) — Constants that describe how a sample’s time period overlaps with the target time period.

### Creating quantity sample predicates

- [`predicateForQuantitySamples(with:quantity:)`](hkquery/predicateforquantitysamples(with_quantity_)~7e5ab0.md) — Returns a predicate that matches samples based on the target quantity.

### Creating category sample predicates

- [`predicateForCategorySamples(with:value:)`](hkquery/predicateforcategorysamples(with_value_)~3a557e.md) — Returns a predicate that checks a category sample’s value. *(deprecated)*
- [`HKCategoryValuePredicateProviding`](hkcategoryvaluepredicateproviding.md) — A protocol for objects that produce predicates that match category value samples.

### Creating clinical record predicates

- [`predicateForClinicalRecords(from:fhirResourceType:identifier:)`](hkquery/predicateforclinicalrecords(from_fhirresourcetype_identifier_)~2f5806.md) — Returns a predicate for a specific FHIR resource.
- [`predicateForClinicalRecords(withFHIRResourceType:)`](hkquery/predicateforclinicalrecords(withfhirresourcetype_)~af0ed0.md) — Returns a predicate for a specific FHIR type.
- [`predicateForVerifiableClinicalRecords(withRelevantDateWithin:)`](hkquery/predicateforverifiableclinicalrecords(withrelevantdatewithin_)~69c051.md) — Returns a predicate that finds verifiable health records with a relevant date within the specified range.

### Creating workout predicates

- [`predicateForObjects(from:)`](hkquery/predicateforobjects(from_)-5irg9~88b45a.md) — Returns a predicate that matches any objects that have been associated with the provided workout.
- [`predicateForWorkouts(with:)`](hkquery/predicateforworkouts(with_)~8be1e6.md) — Returns a predicate for matching workouts based on the type of activity.
- [`predicateForWorkouts(activityPredicate:)`](hkquery/predicateforworkouts(activitypredicate_)~579e74.md) — Returns a predicate for matching workouts based on the associated workout activities.
- [`predicateForWorkouts(with:duration:)`](hkquery/predicateforworkouts(with_duration_)~449acb.md) — Returns a predicate for matching workouts based on their duration.
- [`predicateForWorkouts(operatorType:quantityType:averageQuantity:)`](hkquery/predicateforworkouts(operatortype_quantitytype_averagequantity_)~9ed375.md) — Returns a predicate for matching workouts based the average value of an associated quantity type.
- [`predicateForWorkouts(operatorType:quantityType:maximumQuantity:)`](hkquery/predicateforworkouts(operatortype_quantitytype_maximumquantity_)~631348.md) — Returns a predicate for matching workout activities based the maximum value of an associated quantity type.
- [`predicateForWorkouts(operatorType:quantityType:minimumQuantity:)`](hkquery/predicateforworkouts(operatortype_quantitytype_minimumquantity_)~fe89a3.md) — Returns a predicate for matching workout activities based the minimum value of an associated quantity type.
- [`predicateForWorkouts(operatorType:quantityType:sumQuantity:)`](hkquery/predicateforworkouts(operatortype_quantitytype_sumquantity_)~889e5a.md) — Returns a predicate for matching workout activities based the sum of an associated quantity type.
- [`predicateForWorkouts(with:totalDistance:)`](hkquery/predicateforworkouts(with_totaldistance_)~abcd68.md) — Returns a predicate for matching workouts based on the total distance traveled. *(deprecated)*
- [`predicateForWorkouts(with:totalEnergyBurned:)`](hkquery/predicateforworkouts(with_totalenergyburned_)~c35a54.md) — Returns a predicate for matching workouts based on the total energy burned. *(deprecated)*
- [`predicateForWorkouts(with:totalFlightsClimbed:)`](hkquery/predicateforworkouts(with_totalflightsclimbed_)~deefcf.md) — Returns a predicate that matches workout samples based on the number of flights climbed. *(deprecated)*
- [`predicateForWorkouts(with:totalSwimmingStrokeCount:)`](hkquery/predicateforworkouts(with_totalswimmingstrokecount_)~8be7a9.md) — Returns a predicate that matches workout samples based on the number of strokes while swimming. *(deprecated)*

### Creating workout activity predicates

- [`predicateForWorkoutActivities(workoutActivityType:)`](hkquery/predicateforworkoutactivities(workoutactivitytype_)~3371c0.md) — Returns a predicate for workout activities based on the type of activity performed.
- [`predicateForWorkoutActivities(operatorType:duration:)`](hkquery/predicateforworkoutactivities(operatortype_duration_)~9dfac3.md) — Returns a predicate for matching workout activities based on their duration.
- [`predicateForWorkoutActivities(start:end:options:)`](hkquery/predicateforworkoutactivities(start_end_options_)~c7184c.md) — Returns a predicate for workout activities that occur between the start and end date.
- [`predicateForWorkoutActivities(operatorType:quantityType:averageQuantity:)`](hkquery/predicateforworkoutactivities(operatortype_quantitytype_averagequantity_)~90a3c3.md) — Returns a predicate for matching workout activities based the average value of an associated quantity type.
- [`predicateForWorkoutActivities(operatorType:quantityType:maximumQuantity:)`](hkquery/predicateforworkoutactivities(operatortype_quantitytype_maximumquantity_)~5cb1b3.md) — Returns a predicate for matching workout activities based the maximum value of an associated quantity type.
- [`predicateForWorkoutActivities(operatorType:quantityType:minimumQuantity:)`](hkquery/predicateforworkoutactivities(operatortype_quantitytype_minimumquantity_)~206917.md) — Returns a predicate for matching workout activities based the minimum value of an associated quantity type.
- [`predicateForWorkoutActivities(operatorType:quantityType:sumQuantity:)`](hkquery/predicateforworkoutactivities(operatortype_quantitytype_sumquantity_)~8dfa3d.md) — Returns a predicate for matching workout activities based the sum of an associated quantity type.

### Creating activity summary predicates

- [`predicateForActivitySummary(with:)`](hkquery/predicateforactivitysummary(with_)~06dd69.md) — Returns a predicate that matches the activity summary for the specified day.
- [`predicate(forActivitySummariesBetweenStart:end:)`](hkquery/predicate(foractivitysummariesbetweenstart_end_)~219811.md) — Returns a predicate for matching all the activity summaries that fall between the days identified by the start and end date components.

### Creating electrocardiogram predicates

- [`predicateForElectrocardiograms(classification:)`](hkquery/predicateforelectrocardiograms(classification_)~654a19.md) — Returns a predicate that matches electrocardiogram samples with the specified classification.
- [`predicateForElectrocardiograms(symptomsStatus:)`](hkquery/predicateforelectrocardiograms(symptomsstatus_)~1a6918.md) — Returns a predicate that matches electrocardiogram samples with the specified symptom status.
- [`predicateForObjectsAssociated(electrocardiogram:)`](hkquery/predicateforobjectsassociated(electrocardiogram_)~7ef060.md) — Returns a predicate that matches symptom samples associated with the specified electrocardiogram.

### Creating predicate format strings

- [Predicate format strings](predicate-format-strings.md) — Formatting strings for creating predicates.

### Creating sort descriptors

- [HealthKit sort descriptors](healthkit-sort-descriptors.md) — Identifiers for sorting results.

### Type Methods

- [`predicateForMedicationDoseEvent(medicationConceptIdentifier:)`](hkquery/predicateformedicationdoseevent(medicationconceptidentifier_)~309ab4.md)
- [`predicateForMedicationDoseEvent(medicationConceptIdentifiers:)`](hkquery/predicateformedicationdoseevent(medicationconceptidentifiers_)~4afcf3.md)
- [`predicateForMedicationDoseEvent(scheduledDate:)`](hkquery/predicateformedicationdoseevent(scheduleddate_)~056b36.md)
- [`predicateForMedicationDoseEvent(scheduledDates:)`](hkquery/predicateformedicationdoseevent(scheduleddates_)~b28a5f.md)
- [`predicateForMedicationDoseEvent(scheduledStart:end:)`](hkquery/predicateformedicationdoseevent(scheduledstart_end_)~42ed76.md)
- [`predicateForMedicationDoseEvent(status:)`](hkquery/predicateformedicationdoseevent(status_)~a0062a.md)
- [`predicateForMedicationDoseEvent(statuses:)`](hkquery/predicateformedicationdoseevent(statuses_)~a150f2.md)
- [`predicateForStatesOfMind(with:)`](hkquery/predicateforstatesofmind(with_)-3iyym~8fbd0d.md)
- [`predicateForStatesOfMind(with:)`](hkquery/predicateforstatesofmind(with_)-6obe4~df1c56.md)
- [`predicateForStatesOfMind(with:)`](hkquery/predicateforstatesofmind(with_)-9fny6~161830.md)
- [`predicateForStatesOfMind(withValence:operatorType:)`](hkquery/predicateforstatesofmind(withvalence_operatortype_)~806ce7.md)
- [`predicateForUserAnnotatedMedications(hasSchedule:)`](hkquery/predicateforuserannotatedmedications(hasschedule_)~be9a25.md)
- [`predicateForUserAnnotatedMedications(isArchived:)`](hkquery/predicateforuserannotatedmedications(isarchived_)~5a31ba.md)
- [`predicateForWorkoutEffortSamplesRelated(workout:activity:)`](hkquery/predicateforworkouteffortsamplesrelated(workout_activity_)~91e0ae.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`HKActivitySummaryQuery`](hkactivitysummaryquery.md) — A query for reading activity summary objects from the HealthKit store.
- [`HKAnchoredObjectQuery`](hkanchoredobjectquery.md) — A query that returns changes to the HealthKit store, including a snapshot of new changes and continuous monitoring as a long-running query.
- [`HKCorrelationQuery`](hkcorrelationquery.md) — A query that performs complex searches based on the correlation’s contents, and returns a snapshot of all matching samples.
- [`HKDocumentQuery`](hkdocumentquery.md) — A query that returns a snapshot of all matching documents currently saved in the HealthKit store.
- [`HKElectrocardiogramQuery`](hkelectrocardiogramquery.md) — A query that returns the underlying voltage measurements for an electrocardiogram sample.
- [`HKHeartbeatSeriesQuery`](hkheartbeatseriesquery.md) — A query that returns the heartbeat data contained in a heartbeat series sample.
- [`HKObserverQuery`](hkobserverquery.md) — A long-running query that monitors the HealthKit store and updates your app when the HealthKit store saves or deletes a matching sample.
- [`HKQuantitySeriesSampleQuery`](hkquantityseriessamplequery.md) — A query that accesses the series data associated with a quantity sample.
- [`HKSampleQuery`](hksamplequery.md) — A general query that returns a snapshot of all the matching samples currently saved in the HealthKit store.
- [`HKSourceQuery`](hksourcequery.md) — A query that returns a list of sources, such as apps and devices, that have saved matching queries to the HealthKit store.
- [`HKStatisticsCollectionQuery`](hkstatisticscollectionquery.md) — A query that performs multiple statistics queries over a series of fixed-length time intervals.
- [`HKStatisticsQuery`](hkstatisticsquery.md) — A query that performs statistical calculations over a set of matching quantity samples, and returns the results.
- [`HKUserAnnotatedMedicationQuery`](hkuserannotatedmedicationquery.md)
- [`HKVerifiableClinicalRecordQuery`](hkverifiableclinicalrecordquery.md) — A query for one-time access to a SMART Health Card or EU Digital COVID Certificate.
- [`HKWorkoutEffortRelationshipQuery`](hkworkouteffortrelationshipquery.md)
- [`HKWorkoutRouteQuery`](hkworkoutroutequery.md) — A query to access the location data stored in a workout route.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Related Documentation

- [`HKActivitySummaryQuery`](hkactivitysummaryquery.md) — A query for reading activity summary objects from the HealthKit store.
- [`HKAnchoredObjectQuery`](hkanchoredobjectquery.md) — A query that returns changes to the HealthKit store, including a snapshot of new changes and continuous monitoring as a long-running query.
- [`HKDocumentQuery`](hkdocumentquery.md) — A query that returns a snapshot of all matching documents currently saved in the HealthKit store.
- [`HKObserverQuery`](hkobserverquery.md) — A long-running query that monitors the HealthKit store and updates your app when the HealthKit store saves or deletes a matching sample.
- [`HKSourceQuery`](hksourcequery.md) — A query that returns a list of sources, such as apps and devices, that have saved matching queries to the HealthKit store.
- [`HKStatisticsQuery`](hkstatisticsquery.md) — A query that performs statistical calculations over a set of matching quantity samples, and returns the results.
- [`HKStatisticsCollectionQuery`](hkstatisticscollectionquery.md) — A query that performs multiple statistics queries over a series of fixed-length time intervals.
- [`HKWorkoutRouteQuery`](hkworkoutroutequery.md) — A query to access the location data stored in a workout route.

### Basic queries

- [`HKSampleQueryDescriptor`](hksamplequerydescriptor.md) — A query interface that reads samples using Swift concurrency.
- [`HKSampleQuery`](hksamplequery.md) — A general query that returns a snapshot of all the matching samples currently saved in the HealthKit store.
- [`HKCorrelationQuery`](hkcorrelationquery.md) — A query that performs complex searches based on the correlation’s contents, and returns a snapshot of all matching samples.
- [`HKQueryDescriptor`](hkquerydescriptor.md) — A descriptor that specifies a set of samples based on the data type and a predicate.
