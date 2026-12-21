cmake_minimum_required(VERSION 3.22.1)
project(srx_jni LANGUAGES C)

set(SRX_INCLUDE_DIR "${CMAKE_CURRENT_SOURCE_DIR}/../../../../../../crates/srx-mobile/include")
set(SRX_MOBILE_SO "${CMAKE_CURRENT_SOURCE_DIR}/../jniLibs/${ANDROID_ABI}/libsrx_mobile.so")

add_library(srx_mobile SHARED IMPORTED)
set_target_properties(srx_mobile PROPERTIES IMPORTED_LOCATION "${SRX_MOBILE_SO}")

add_library(srx_jni SHARED srx_jni.c)
target_include_directories(srx_jni PRIVATE "${SRX_INCLUDE_DIR}")
target_link_options(srx_jni PRIVATE "-Wl,-z,max-page-size=16384" "-Wl,-z,common-page-size=16384")
target_link_libraries(srx_jni srx_mobile log)
