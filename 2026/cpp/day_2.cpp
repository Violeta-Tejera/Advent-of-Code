#include <cctype>
#include <cstdio>
#include <fstream>

int main(){
    std::ifstream f("data/input_2.txt");
    std::string program = "roygbv";
    int distance = 0, idx = 0, steps = 0;
    char c;

    int size = program.length();

    while (f.get(c)){
        if(c == '\n') continue;
        
        do{
            idx = (idx+1) % size;
            steps++;
        }while(c != program[idx]);

        distance += steps;
        steps = 0;
    }

    printf("Solution: %d\n", distance);
    f.close();
}