#include "dualui.h"
#include <stdio.h>
#include <string.h>

static void event(const uint8_t *data, size_t n, void *user) {
    (void)user;
    fwrite(data, 1, n, stdout);
    putchar('\n');
}

int main(int argc, char **argv) {
    const char *spec = "{\"name\":\"Library\",\"views\":[{\"id\":\"books\","
        "\"label\":\"Books\",\"icon\":\"book\",\"filter\":\"all\"}],"
        "\"items\":[{\"id\":\"one\",\"title\":\"The first book\",\"body\":\"A native C host.\"}]}";
    if (argc > 1 && strcmp(argv[1], "--check")==0) {
        return dualui_run((const uint8_t *)"{}", 2, event, NULL) == 1 ? 0 : 1;
    }
    return dualui_run((const uint8_t *)spec, strlen(spec), event, NULL);
}
