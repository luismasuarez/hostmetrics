# R8 rules for the release build. kotlinx.serialization, OkHttp and Compose
# ship their own consumer rules; these cover the generated serializers and the
# embedded QR scanner.

-keepattributes *Annotation*, InnerClasses, Signature

# Keep the generated serializers for the DTOs even if only referenced by name.
-keepclassmembers class **$$serializer {
    *** descriptor;
}
-keepclasseswithmembers class dev.hostmetrics.app.data.model.** {
    kotlinx.serialization.KSerializer serializer(...);
}

# ZXing embedded scanner uses reflection for its activities.
-keep class com.journeyapps.barcodescanner.** { *; }
-keep class com.google.zxing.** { *; }

# Keep line numbers for readable crash reports without keeping the source file.
-keepattributes SourceFile,LineNumberTable
-renamesourcefileattribute SourceFile
