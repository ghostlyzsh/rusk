#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

typedef struct {
    uint64_t type;
    uint64_t value;
} AnyValue;
enum {
    TYPE_VOID = 0,
    TYPE_NUMBER = 1,
    TYPE_TEXT = 2,
    TYPE_BOOL = 3,
};

AnyValue dynamic_add(uint64_t lhs_type, uint64_t lhs_value, uint64_t rhs_type, uint64_t rhs_value) {
    if (lhs_type == rhs_type && lhs_type == TYPE_NUMBER) {
        AnyValue result;
        result.type = TYPE_NUMBER;
        result.value = lhs_value + rhs_value;
        return result;
    }
    AnyValue result;
    result.type = TYPE_VOID;
    result.value = 0;
    return result;
}
AnyValue dynamic_sub(uint64_t lhs_type, uint64_t lhs_value, uint64_t rhs_type, uint64_t rhs_value) {
    if (lhs_type == rhs_type && lhs_type == TYPE_NUMBER) {
        AnyValue result;
        result.type = TYPE_NUMBER;
        result.value = lhs_value - rhs_value;
        return result;
    }
    AnyValue result;
    result.type = TYPE_VOID;
    result.value = 0;
    return result;
}
AnyValue dynamic_mul(uint64_t lhs_type, uint64_t lhs_value, uint64_t rhs_type, uint64_t rhs_value) {
    if (lhs_type == rhs_type && lhs_type == TYPE_NUMBER) {
        AnyValue result;
        result.type = TYPE_NUMBER;
        result.value = lhs_value * rhs_value;
        return result;
    }
    AnyValue result;
    result.type = TYPE_VOID;
    result.value = 0;
    return result;
}
AnyValue dynamic_div(uint64_t lhs_type, uint64_t lhs_value, uint64_t rhs_type, uint64_t rhs_value) {
    if (lhs_type == rhs_type && lhs_type == TYPE_NUMBER) {
        AnyValue result;
        result.type = TYPE_NUMBER;
        result.value = lhs_value / rhs_value;
        return result;
    }
    AnyValue result;
    result.type = TYPE_VOID;
    result.value = 0;
    return result;
}
AnyValue dynamic_gt(uint64_t lhs_type, uint64_t lhs_value, uint64_t rhs_type, uint64_t rhs_value) {
    if (lhs_type == rhs_type && lhs_type == TYPE_NUMBER) {
        AnyValue result;
        result.type = TYPE_BOOL;
        result.value = lhs_value > rhs_value;
        return result;
    }
    AnyValue result;
    result.type = TYPE_VOID;
    result.value = 0;
    return result;
}
AnyValue dynamic_lt(uint64_t lhs_type, uint64_t lhs_value, uint64_t rhs_type, uint64_t rhs_value) {
    if (lhs_type == rhs_type && lhs_type == TYPE_NUMBER) {
        AnyValue result;
        result.type = TYPE_BOOL;
        result.value = lhs_value < rhs_value;
        return result;
    }
    AnyValue result;
    result.type = TYPE_VOID;
    result.value = 0;
    return result;
}
AnyValue dynamic_gteq(uint64_t lhs_type, uint64_t lhs_value, uint64_t rhs_type, uint64_t rhs_value) {
    if (lhs_type == rhs_type && lhs_type == TYPE_NUMBER) {
        AnyValue result;
        result.type = TYPE_BOOL;
        result.value = lhs_value >= rhs_value;
        return result;
    }
    AnyValue result;
    result.type = TYPE_VOID;
    result.value = 0;
    return result;
}
AnyValue dynamic_lteq(uint64_t lhs_type, uint64_t lhs_value, uint64_t rhs_type, uint64_t rhs_value) {
    if (lhs_type == rhs_type && lhs_type == TYPE_NUMBER) {
        AnyValue result;
        result.type = TYPE_BOOL;
        result.value = lhs_value <= rhs_value;
        return result;
    }
    AnyValue result;
    result.type = TYPE_VOID;
    result.value = 0;
    return result;
}

void expected_bool(uint64_t type_id) {
    printf("Type error: expected bool, got \n");
    exit(1);
}