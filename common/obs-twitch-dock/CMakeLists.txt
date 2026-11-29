cmake_minimum_required(VERSION 3.20)
project(obs-twitch-dock LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_AUTOMOC ON)

# libobs' CMake config pulls in SIMDe, which Arch does not install, so use the
# pkg-config files the obs-studio package ships instead.
find_package(PkgConfig REQUIRED)
pkg_check_modules(OBS REQUIRED libobs obs-frontend-api)
pkg_get_variable(OBS_INCLUDEDIR libobs includedir)
find_package(Qt6 REQUIRED COMPONENTS Widgets Network)

add_library(obs-twitch-dock MODULE chat-dock.cpp stream-info.cpp)
# The package keeps its headers under <includedir>/obs.
target_include_directories(obs-twitch-dock PRIVATE ${OBS_INCLUDE_DIRS} ${OBS_INCLUDEDIR}/obs)
target_link_libraries(obs-twitch-dock PRIVATE ${OBS_LIBRARIES} Qt6::Widgets Qt6::Network)
set_target_properties(obs-twitch-dock PROPERTIES PREFIX "")

install(TARGETS obs-twitch-dock DESTINATION bin/64bit)
