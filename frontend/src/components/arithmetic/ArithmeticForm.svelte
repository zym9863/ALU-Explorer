<script lang="ts">
  import { createEventDispatcher } from 'svelte'
  import type { ArithmeticRequest, NumberBase, OperationType } from '../../types/arithmetic'

  export let disabled = false

  const dispatch = createEventDispatcher<{
    calculate: ArithmeticRequest
    clear: void
  }>()

  // 表单数据
  let operand1 = '10'
  let operand2 = '5'
  let inputBase: NumberBase = 'Decimal'
  let operation: OperationType = 'Add'
  let outputBase: NumberBase = 'Decimal'

  // 进制选项
  const baseOptions: { value: NumberBase; label: string }[] = [
    { value: 'Binary', label: '二进制' },
    { value: 'Decimal', label: '十进制' },
    { value: 'Hexadecimal', label: '十六进制' },
  ]

  // 运算类型选项
  const operationOptions: { value: OperationType; label: string; symbol: string }[] = [
    { value: 'Add', label: '加法', symbol: '+' },
    { value: 'Subtract', label: '减法', symbol: '-' },
    { value: 'Multiply', label: '乘法', symbol: '×' },
    { value: 'Divide', label: '除法', symbol: '÷' },
  ]

  /**
   * 处理表单提交
   */
  function handleSubmit() {
    if (!operand1.trim() || !operand2.trim()) {
      alert('请输入有效的操作数')
      return
    }

    const request: ArithmeticRequest = {
      operand1: operand1.trim(),
      operand2: operand2.trim(),
      input_base: inputBase,
      operation,
      output_base: outputBase,
    }

    dispatch('calculate', request)
  }

  /**
   * 清除表单
   */
  function handleClear() {
    operand1 = ''
    operand2 = ''
    dispatch('clear')
  }

  /**
   * 获取进制输入提示
   */
  function getPlaceholder(base: NumberBase): string {
    switch (base) {
      case 'Binary':
        return '例如: 1010 或 0b1010'
      case 'Decimal':
        return '例如: 42'
      case 'Hexadecimal':
        return '例如: FF 或 0xFF'
      default:
        return ''
    }
  }

  /**
   * 验证输入格式
   */
  function validateInput(value: string, base: NumberBase): boolean {
    if (!value.trim()) return false
    
    const cleaned = value.trim().toLowerCase()
    
    switch (base) {
      case 'Binary':
        const binaryStr = cleaned.replace(/^0b/, '')
        return /^[01]+$/.test(binaryStr)
      case 'Decimal':
        return /^-?\d+$/.test(cleaned)
      case 'Hexadecimal':
        const hexStr = cleaned.replace(/^0x/, '')
        return /^[0-9a-f]+$/.test(hexStr)
      default:
        return false
    }
  }

  // 响应式验证
  $: operand1Valid = validateInput(operand1, inputBase)
  $: operand2Valid = validateInput(operand2, inputBase)
  $: formValid = operand1Valid && operand2Valid
</script>

<form on:submit|preventDefault={handleSubmit} class="arithmetic-form">
  <!-- 操作数输入 -->
  <div class="form-group">
    <label for="operand1">第一个操作数:</label>
    <input
      id="operand1"
      type="text"
      bind:value={operand1}
      placeholder={getPlaceholder(inputBase)}
      class="input"
      class:invalid={operand1 && !operand1Valid}
      {disabled}
    />
    {#if operand1 && !operand1Valid}
      <div class="validation-error">
        输入格式不正确，请检查{baseOptions.find(b => b.value === inputBase)?.label}格式
      </div>
    {/if}
  </div>

  <div class="form-group">
    <label for="operand2">第二个操作数:</label>
    <input
      id="operand2"
      type="text"
      bind:value={operand2}
      placeholder={getPlaceholder(inputBase)}
      class="input"
      class:invalid={operand2 && !operand2Valid}
      {disabled}
    />
    {#if operand2 && !operand2Valid}
      <div class="validation-error">
        输入格式不正确，请检查{baseOptions.find(b => b.value === inputBase)?.label}格式
      </div>
    {/if}
  </div>

  <!-- 进制选择 -->
  <div class="form-group">
    <label for="input-base">输入进制:</label>
    <select id="input-base" bind:value={inputBase} class="select" {disabled}>
      {#each baseOptions as option}
        <option value={option.value}>{option.label}</option>
      {/each}
    </select>
  </div>

  <!-- 运算类型选择 -->
  <div class="form-group">
    <label for="operation">运算类型:</label>
    <select id="operation" bind:value={operation} class="select" {disabled}>
      {#each operationOptions as option}
        <option value={option.value}>{option.label} ({option.symbol})</option>
      {/each}
    </select>
  </div>

  <!-- 输出进制选择 -->
  <div class="form-group">
    <label for="output-base">输出进制:</label>
    <select id="output-base" bind:value={outputBase} class="select" {disabled}>
      {#each baseOptions as option}
        <option value={option.value}>{option.label}</option>
      {/each}
    </select>
  </div>

  <!-- 按钮组 -->
  <div class="button-group">
    <button 
      type="submit" 
      class="btn btn-primary"
      disabled={disabled || !formValid}
    >
      {disabled ? '计算中...' : '开始计算'}
    </button>
    <button 
      type="button" 
      class="btn btn-secondary"
      on:click={handleClear}
      {disabled}
    >
      清除
    </button>
  </div>
</form>

<style>
  .arithmetic-form {
    display: flex;
    flex-direction: column;
    gap: 1rem;
  }

  .form-group {
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
  }

  .form-group label {
    font-weight: 600;
    color: #333;
    font-size: 0.9rem;
  }

  .input.invalid {
    border-color: #dc3545;
    box-shadow: 0 0 0 2px rgba(220, 53, 69, 0.25);
  }

  .validation-error {
    color: #dc3545;
    font-size: 0.8rem;
    margin-top: 0.25rem;
  }

  .button-group {
    display: flex;
    gap: 0.5rem;
    margin-top: 0.5rem;
  }

  .btn-primary {
    background: #667eea;
    flex: 1;
  }

  .btn-primary:hover:not(:disabled) {
    background: #5a6fd8;
  }

  .btn-secondary {
    background: #6c757d;
    flex: 0 0 auto;
  }

  .btn-secondary:hover:not(:disabled) {
    background: #5a6268;
  }
</style>
