import { useState, useCallback } from 'react';

export interface ValidationRule {
  validate: (value: string) => boolean;
  message: string;
}

export interface ValidationRules {
  required?: string;
  minLength?: number;
  maxLength?: number;
  pattern?: RegExp;
  custom?: ValidationRule[];
}

export interface ValidationResult {
  isValid: boolean;
  error: string | null;
}

export function useInputValidation(rules: ValidationRules) {
  const [error, setError] = useState<string | null>(null);
  const [touched, setTouched] = useState(false);

  const validate = useCallback(
    (value: string): ValidationResult => {
      if (rules.required && !value.trim()) {
        return { isValid: false, error: rules.required };
      }

      if (rules.minLength && value.trim().length < rules.minLength) {
        return { isValid: false, error: `Must be at least ${rules.minLength} characters` };
      }

      if (rules.maxLength && value.length > rules.maxLength) {
        return { isValid: false, error: `Must be less than ${rules.maxLength} characters` };
      }

      if (rules.pattern && !rules.pattern.test(value)) {
        return { isValid: false, error: 'Invalid format' };
      }

      if (rules.custom) {
        for (const rule of rules.custom) {
          if (!rule.validate(value)) {
            return { isValid: false, error: rule.message };
          }
        }
      }

      return { isValid: true, error: null };
    },
    [rules]
  );

  const handleBlur = useCallback(() => {
    setTouched(true);
  }, []);

  const validateAndSet = useCallback(
    (value: string): boolean => {
      const result = validate(value);
      setError(result.error);
      return result.isValid;
    },
    [validate]
  );

  const clearError = useCallback(() => {
    setError(null);
  }, []);

  const reset = useCallback(() => {
    setError(null);
    setTouched(false);
  }, []);

  return {
    error,
    touched,
    isValid: !error,
    validate,
    validateAndSet,
    handleBlur,
    clearError,
    reset,
  };
}

export const apiKeyRules: ValidationRules = {
  required: 'API key is required',
  minLength: 10,
  custom: [
    {
      validate: (value: string) => {
        if (!value) return true;
        return !value.includes(' ');
      },
      message: 'API key should not contain spaces',
    },
  ],
};

export const messageRules: ValidationRules = {
  required: 'Message cannot be empty',
  minLength: 1,
  maxLength: 10000,
};

export const modelNameRules: ValidationRules = {
  required: 'Please select a model',
};
