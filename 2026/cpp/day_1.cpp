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
    std::string key1, key2, key3;

    for(const auto& [key, value] : map){
        if(value > max1){
            max3 = max2;
            key3 = key2;
            max2 = max1;
            key2 = key1;
            max1 = value;
            key1 = key;
        }else if(value > max2){
            max3 = max2;
            key3 = key2;
            max2 = value;
            key2 = key;
        }else if(value > max3){
            max3 = value;
            key3 = key;
        }
    }

    //printf("%s: %d\n", key1.c_str(), max1);
    //printf("%s: %d\n", key2.c_str(), max2);
    //printf("%s: %d\n", key3.c_str(), max3);
    printf("Solution: %d\n", stoi(key1)*stoi(key2)*stoi(key3));

}