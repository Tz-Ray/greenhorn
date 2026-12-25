/* Flies landings and prints how they end: fly FIRST COUNT [weights in 32nds]. Without weights, escapement's own guidance flies. */
#include "brain.h"

#include <stdio.h>
#include <stdlib.h>

int main(int argc, char **argv)
{
    if (argc != 3 && argc != 3 + (int)sizeof(struct brain))
        return fprintf(stderr, "wants %d weights\n", (int)sizeof(struct brain)), 1;
    struct brain brain = {0};
    for (int i = 3; i < argc; i++)
        ((int8_t *)&brain)[i - 3] = (int8_t)atoi(argv[i]);
    uint32_t first = (uint32_t)atoi(argv[1]), count = (uint32_t)atoi(argv[2]);
    for (uint32_t seed = first; seed < first + count; seed++) {
        struct craft craft;
        struct sensors sensors = {0};
        struct actuators actuators = {0};
        struct state state = {0};
        struct command command = {.thrust = GRAVITY};
        craft_begin(&craft, seed);
        while (craft.outcome == FLYING) {
            craft_step(&craft, &actuators, &sensors);
            if (craft.steps % 5 == 0)
                steer(&actuators, &command, &sensors);
            if (craft.steps % 10 == 0)
                estimate(&state, &sensors, craft.steps * STEP_US);
            if (craft.steps % 40 == 0 && state.place_count != 0) {
                if (argc > 3)
                    decide(&command, &state, &brain);
                else
                    guide(&command, &state);
            }
        }
        printf("%u %d %u %lld %lld %lld %lld %lld\n", seed, craft.outcome, craft.steps, (long long)craft.x, (long long)craft.y, (long long)craft.vx, (long long)craft.vy, (long long)craft.tilt);
    }
    return 0;
}
