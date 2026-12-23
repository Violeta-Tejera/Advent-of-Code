all:
	mkdir -p bin
	for f in day_*.cpp; do g++ "$$f" -o "bin/$${f%.cpp}"; done

clean:
	rm -rf bin