#include <climits>
#include <cstdio>
#include <string>
#include <unordered_map>
#include <fstream>

int main(){
    std::pmr::unordered_map<std::string, int> map;
    std::ifstream f("data/input_1.txt");

    std::string s;
    while(std::getline(f, s)){
        map[s]++;
    }
    f.close();

    int max1 = 0, max2 = 0, max3 = 0;
    int min1 = INT_MAX, min2 = INT_MAX, min3 = INT_MAX;
    std::string key11, key12, key13;
    std::string key21, key22, key23;

    for(const auto& [key, value] : map){
        // Part 1
        if(value > max1){
            max3 = max2;
            key13 = key12;
            max2 = max1;
            key12 = key11;
            max1 = value;
            key11 = key;
        }else if(value > max2){
            max3 = max2;
            key13 = key12;
            max2 = value;
            key12 = key;
        }else if(value > max3){
            max3 = value;
            key13 = key;
        }

        // Part 2
        if(value < min1){
            min3 = min2;
            key23 = key22;
            min2 = min1;
            key22 = key21;
            min1 = value;
            key21 = key;
        }else if(value < min2){
            min3 = min2;
            key23 = key22;
            min2 = value;
            key22 = key;
        }else if(value < min3){
            min3 = value;
            key23 = key;
        }
    }

    // Part 1
    printf("Solution: %d\n", stoi(key11)*stoi(key12)*stoi(key13));

    // Part 2
    printf("Solution: %d\n", stoi(key21)*stoi(key22)*stoi(key23));
}