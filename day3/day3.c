#include <stdio.h>
#include <stdlib.h>
#include <sys/stat.h>

#define TRUE 1
#define FALSE 0

struct tree_map
{
    char *content;
    long long len;
    unsigned long width;
    unsigned long height;
};

long long file_size(const char *filename)
{
    struct stat st;

    if (stat(filename, &st) == 0)
    {
        return (long long)st.st_size;
    }
    else
    {
        perror("Error getting file size");
    }

    return 0;
}

char *read_file(const char *filename)
{
    FILE *datei = fopen(filename, "r");

    if (datei == NULL)
    {
        perror("Fehler beim Öffnen der Datei");
        return NULL;
    }

    long long size = file_size(filename);
    char *content = malloc(size + 1);

    if (content == NULL)
    {
        perror("Fehler beim Allokieren des Speichers");
        fclose(datei);
        return NULL;
    }

    size_t n = fread(content, 1, size, datei);
    content[n] = '\0';

    fclose(datei);

    return content;
}

int get_width(char *content)
{
    int width = 0;
    for (char *p = content; *p != '\n' && *p != '\0'; p++)
    {
        width++;
    }
    return width;
}

char get_field(struct tree_map map, unsigned long x, unsigned long y)
{
    return map.content[y * (map.width + 1) + x];
}

struct tree_map read_tree_map(char *file)
{
    char *content = read_file(file);
    if (content == NULL)
    {
        perror("Fehler beim Lesen der Datei");
        exit(1);
    }

    int width = get_width(content);

    struct tree_map map;
    map.content = content;
    map.len = file_size(file);
    map.width = width;
    map.height = (map.len + 1) / (width + 1);

    return map;
}

int is_square(struct tree_map map, unsigned long x, unsigned long y, unsigned long d)
{
    if (y + d > map.height || x + d > map.width)
    {
        return FALSE;
    }

    return get_field(map, x, y) == '#' &&
           get_field(map, x + d - 1, y) == '#' &&
           get_field(map, x, y + d - 1) == '#' &&
           get_field(map, x + d - 1, y + d - 1) == '#';
}

unsigned long count_squares(struct tree_map map)
{
    unsigned long count = 0;
    for (unsigned long y = 0; y < map.height; y++)
    {
        for (unsigned long x = 0; x < map.width; x++)
        {
            for (unsigned long d = 2; x + d <= map.width && y + d <= map.height; d++)
            {
                if (is_square(map, x, y, d))
                {
                    count++;
                }
            }
        }
    }
    return count;
}

int is_hash(struct tree_map map, long x, long y)
{
    return x >= 0 && y >= 0 && (unsigned long)x < map.width && (unsigned long)y < map.height &&
           get_field(map, x, y) == '#';
}

unsigned long count_rotated_squares(struct tree_map map)
{
    unsigned long count = 0;
    long h = map.height;
    long w = map.width;
    long m = w > h ? w : h;

    for (long y = 0; y < h; y++)
    {
        for (long x = 0; x < w; x++)
        {
            if (!is_hash(map, x, y))
            {
                continue;
            }
            for (long a = 1; a < m; a++)
            {
                for (long b = 0; b < m; b++)
                {
                    if (is_hash(map, x + a, y + b) &&
                        is_hash(map, x + a - b, y + b + a) &&
                        is_hash(map, x - b, y + a))
                    {
                        count++;
                    }
                }
            }
        }
    }
    return count;
}

int main(int argc, char *argv[])
{
    if (argc < 2)
    {
        fprintf(stderr, "Usage: %s <filename>\n", argv[0]);
        return 1;
    }

    struct tree_map map = read_tree_map(argv[1]);
    unsigned long count = count_squares(map);
    printf("Squares: %lu\n", count);
    printf("Rotated squares: %lu\n", count_rotated_squares(map));

    free(map.content);

    return 0;
}
