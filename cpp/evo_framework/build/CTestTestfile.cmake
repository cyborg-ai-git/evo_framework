# CMake generated Testfile for 
# Source directory: /home/cybprgai/Documents/GIT_REPOSITORY/evo_rust/evo_framework/cpp/evo_framework
# Build directory: /home/cybprgai/Documents/GIT_REPOSITORY/evo_rust/evo_framework/cpp/evo_framework/build
# 
# This file includes the relevant testing commands required for 
# testing this directory and lists subdirectories to be tested as well.
add_test(evo_tests "/home/cybprgai/Documents/GIT_REPOSITORY/evo_rust/evo_framework/cpp/evo_framework/build/evo_tests")
set_tests_properties(evo_tests PROPERTIES  _BACKTRACE_TRIPLES "/home/cybprgai/Documents/GIT_REPOSITORY/evo_rust/evo_framework/cpp/evo_framework/CMakeLists.txt;32;add_test;/home/cybprgai/Documents/GIT_REPOSITORY/evo_rust/evo_framework/cpp/evo_framework/CMakeLists.txt;0;")
subdirs("_deps/googletest-build")
subdirs("_deps/googlebenchmark-build")
