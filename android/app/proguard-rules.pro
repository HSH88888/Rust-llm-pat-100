# JNI 진입점(NativePet)과 native 메서드 이름은 R8 이 바꾸면 안 된다.
-keep class com.hsh88888.rustpet.NativePet { *; }
-keepclasseswithmembernames,includedescriptorclasses class * {
    native <methods>;
}
-keep class com.hsh88888.rustpet.MainActivity { *; }
-keep class com.hsh88888.rustpet.PetView { *; }
-keep class com.hsh88888.rustpet.Pet3DView { *; }
-keepclassmembers class * {
    @android.webkit.JavascriptInterface <methods>;
}
-dontwarn org.junit.**
